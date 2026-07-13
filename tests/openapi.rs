use std::collections::BTreeMap;

use expectorate::assert_contents;
use openapiv3::OpenAPI;

#[test]
fn test_openapi() {
    let mut api = haas_stats::server::create_api_description().expect("api description");
    let schema = haas_stats::server::get_openapi(&mut api).expect("openapi schema");
    let schema_str = serde_json::to_string_pretty(&schema).expect("schema should serialize");
    let spec: OpenAPI = serde_json::from_value(schema).expect("schema should parse as OpenAPI");

    assert_eq!(spec.info.title, "Haas Stats API");
    assert!(spec.paths.paths.contains_key("/openapi.json"));
    assert!(spec.paths.paths.contains_key("/ping"));
    assert!(spec.paths.paths.contains_key("/v1/discovery/scan"));
    assert!(spec.paths.paths.contains_key("/v1/machines"));
    assert!(spec.paths.paths.contains_key("/v1/machines/{ip}/devices"));
    assert!(spec.paths.paths.contains_key("/v1/machines/{ip}/events"));
    assert!(spec.paths.paths.contains_key("/v1/machines/{ip}/status"));
    assert!(spec.paths.paths.contains_key("/v1/machines/{ip}/tools"));

    let mut ops_by_tag = BTreeMap::<String, Vec<(String, String)>>::new();
    for (path, _, op) in spec.operations() {
        assert_eq!(
            op.tags.len(),
            1,
            "operation '{}' has {} tags rather than 1",
            op.operation_id.as_ref().expect("operation id"),
            op.tags.len()
        );

        ops_by_tag
            .entry(op.tags.first().expect("operation tag").to_string())
            .or_default()
            .push((
                op.operation_id.as_ref().expect("operation id").to_string(),
                path.to_string(),
            ));
    }

    let mut tags = String::new();
    for (tag, mut ops) in ops_by_tag {
        ops.sort();
        tags.push_str(&format!(r#"API operations found with tag "{tag}""#));
        tags.push_str(&format!("\n{:40} {}\n", "OPERATION ID", "URL PATH"));
        for (operation_id, path) in ops {
            tags.push_str(&format!("{operation_id:40} {path}\n"));
        }
        tags.push('\n');
    }

    assert_contents("openapi/api.json", &schema_str);
    assert_contents("openapi/api-tags.txt", &tags);
}
