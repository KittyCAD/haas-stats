use std::{
    collections::hash_map::DefaultHasher,
    env,
    fmt::Write as _,
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

fn main() {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by cargo"));
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));

    if let Err(err) = build_app(&crate_dir, &out_dir) {
        panic!("failed to build embedded UI: {err}");
    }
}

fn build_app(crate_dir: &Path, out_dir: &Path) -> Result<(), String> {
    let app_dir = crate_dir.join("app");
    emit_rerun_if_changed(&app_dir);
    if is_ts_export_build() && !generated_types_exist(&app_dir) {
        return write_placeholder_app_files(&out_dir.join("app_files.rs"));
    }
    ensure_generated_types(&app_dir)?;
    install_dependencies_if_needed(&app_dir)?;
    run_cmd(&app_dir, "npm", &["run", "build"])?;

    let dist_dir = app_dir.join("dist");
    let index_html = dist_dir.join("index.html");
    let assets_dir = dist_dir.join("assets");
    let mut assets = fs::read_dir(&assets_dir)
        .map_err(|err| format!("read {}: {err}", assets_dir.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| format!("read {}: {err}", assets_dir.display()))?;
    assets.sort();

    write_app_files(&out_dir.join("app_files.rs"), &index_html, &assets)
}

fn ensure_generated_types(app_dir: &Path) -> Result<(), String> {
    if generated_types_exist(app_dir) {
        return Ok(());
    }

    let generated_dir = app_dir.join("src").join("api").join("generated");
    Err(format!(
        "missing generated TypeScript bindings at {}; run `just ts-export` first",
        generated_dir.display()
    ))
}

fn generated_types_exist(app_dir: &Path) -> bool {
    app_dir.join("src").join("api").join("generated").exists()
}

fn is_ts_export_build() -> bool {
    env::var_os("CARGO_FEATURE_TS_RS_EXPORT").is_some()
}

fn write_placeholder_app_files(path: &Path) -> Result<(), String> {
    let content = concat!(
        "pub const INDEX_HTML: &[u8] = b\"\";\n",
        "pub const ASSETS: &[(&str, &str, &[u8])] = &[];\n",
    );
    fs::write(path, content).map_err(|err| format!("write {}: {err}", path.display()))
}

fn install_dependencies_if_needed(app_dir: &Path) -> Result<(), String> {
    let lock_path = app_dir.join("package-lock.json");
    let node_modules = app_dir.join("node_modules");
    let sentinel = node_modules.join(".package-lock.hash");
    let current_hash = file_hash(&lock_path)?;
    let previous_hash = fs::read_to_string(&sentinel).unwrap_or_default();

    if node_modules.exists() && previous_hash == current_hash {
        return Ok(());
    }

    run_cmd_with_retries(
        app_dir,
        "npm",
        &[
            "ci",
            "--no-audit",
            "--no-fund",
            "--fetch-retries",
            "5",
            "--fetch-retry-factor",
            "2",
            "--fetch-retry-mintimeout",
            "1000",
            "--fetch-retry-maxtimeout",
            "60000",
        ],
        3,
    )?;

    fs::write(&sentinel, current_hash).map_err(|err| format!("write {}: {err}", sentinel.display()))
}

fn file_hash(path: &Path) -> Result<String, String> {
    let data = fs::read(path).map_err(|err| format!("read {}: {err}", path.display()))?;
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    Ok(format!("{:016x}", hasher.finish()))
}

fn write_app_files(path: &Path, index_html: &Path, assets: &[PathBuf]) -> Result<(), String> {
    let mut content = String::new();
    writeln!(
        content,
        "pub const INDEX_HTML: &[u8] = include_bytes!(\"{}\");",
        index_html.display()
    )
    .map_err(|err| err.to_string())?;
    writeln!(content, "pub const ASSETS: &[(&str, &str, &[u8])] = &[").map_err(|err| err.to_string())?;

    for asset_path in assets {
        let asset_name = asset_path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("asset path is not valid utf-8: {}", asset_path.display()))?;
        writeln!(
            content,
            "(\"{asset_name}\", \"{}\", include_bytes!(\"{}\")),",
            content_type(asset_name)?,
            asset_path.display()
        )
        .map_err(|err| err.to_string())?;
    }

    writeln!(content, "];").map_err(|err| err.to_string())?;
    fs::write(path, content).map_err(|err| format!("write {}: {err}", path.display()))
}

fn content_type(asset_name: &str) -> Result<&'static str, String> {
    match asset_name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("css") => Ok("text/css; charset=utf-8"),
        Some("js") => Ok("application/javascript; charset=utf-8"),
        Some("svg") => Ok("image/svg+xml"),
        Some("png") => Ok("image/png"),
        Some("jpg" | "jpeg") => Ok("image/jpeg"),
        Some("webp") => Ok("image/webp"),
        Some("woff2") => Ok("font/woff2"),
        _ => Err(format!("unknown asset type for {asset_name}")),
    }
}

fn run_cmd(dir: &Path, cmd: &str, args: &[&str]) -> Result<(), String> {
    let full_cmd = format!("{cmd} {}", args.join(" "));
    let status = Command::new(cmd)
        .args(args)
        .current_dir(dir)
        .status()
        .map_err(|err| format!("run `{full_cmd}` in {}: {err}", dir.display()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{full_cmd}` failed with {status}"))
    }
}

fn run_cmd_with_retries(dir: &Path, cmd: &str, args: &[&str], max_attempts: u32) -> Result<(), String> {
    for attempt in 1..=max_attempts {
        match run_cmd(dir, cmd, args) {
            Ok(()) => return Ok(()),
            Err(err) if attempt < max_attempts => {
                eprintln!("{err}; retrying ({attempt}/{max_attempts})");
                thread::sleep(Duration::from_secs(u64::from(attempt)));
            }
            Err(err) => return Err(err),
        }
    }
    Err(format!("{cmd} retry loop ended unexpectedly"))
}

fn emit_rerun_if_changed(app_dir: &Path) {
    for path in [
        app_dir.join("package.json"),
        app_dir.join("package-lock.json"),
        app_dir.join("vite.config.ts"),
        app_dir.join("tsconfig.json"),
        app_dir.join("tsconfig.app.json"),
        app_dir.join("tsconfig.node.json"),
        app_dir.join("index.html"),
        app_dir.join(".storybook"),
        app_dir.join("src"),
    ] {
        println!("cargo::rerun-if-changed={}", path.display());
    }
}
