use dropshot::{ErrorStatusCode, HttpError};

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
            HaasStatsError::MachineUnavailable(_) => HttpError {
                status_code: ErrorStatusCode::SERVICE_UNAVAILABLE,
                error_code: Some("MachineUnavailable".to_string()),
                external_message: message.clone(),
                internal_message: message,
                headers: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machine_unavailable_error_keeps_actionable_external_message() {
        let error: HttpError = HaasStatsError::MachineUnavailable("tcp connect error: host is down".to_string()).into();

        assert_eq!(error.status_code, ErrorStatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(error.error_code.as_deref(), Some("MachineUnavailable"));
        assert_eq!(
            error.external_message,
            "Haas machine unavailable: tcp connect error: host is down"
        );
    }
}
