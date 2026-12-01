"""Safe errors for the collector transport and protocol."""


class HaasError(ValueError):
    """The supplied collector could not be read."""


class InvalidBackendURL(HaasError):
    """The collector setting is not a valid origin."""


class AuthError(HaasError):
    """The collector rejected its reader credential."""


class ProtocolError(HaasError):
    """The collector response did not match the API contract."""
