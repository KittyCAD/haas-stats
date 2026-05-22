use dropshot::HttpError;

#[derive(Debug, thiserror::Error)]
pub enum HaasStatsError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("cache error: {0}")]
    Cache(String),
    #[error("Haas machine unavailable: {0}")]
    MachineUnavailable(String),
    #[error("MTConnect response was not valid UTF-8")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("failed to parse MTConnect response: {0}")]
    ParseMtConnect(#[from] quick_xml::DeError),
}

impl From<anyhow::Error> for HaasStatsError {
    fn from(error: anyhow::Error) -> Self {
        Self::Cache(error.to_string())
    }
}

impl From<crate::haas::HaasError> for HaasStatsError {
    fn from(error: crate::haas::HaasError) -> Self {
        Self::MachineUnavailable(error.to_string())
    }
}

impl From<HaasStatsError> for HttpError {
    fn from(error: HaasStatsError) -> Self {
        let message = error.to_string();
        match error {
            HaasStatsError::InvalidRequest(_) => {
                HttpError::for_bad_request(Some("InvalidRequest".to_string()), message)
            }
            HaasStatsError::Cache(_) | HaasStatsError::ParseMtConnect(_) | HaasStatsError::Utf8(_) => {
                HttpError::for_internal_error(message)
            }
            HaasStatsError::MachineUnavailable(_) => {
                HttpError::for_unavail(Some("MachineUnavailable".to_string()), message)
            }
        }
    }
}
