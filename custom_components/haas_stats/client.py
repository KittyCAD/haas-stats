"""Read bounded data from one authenticated collector origin."""

import json
from urllib.parse import urlsplit

from aiohttp import ClientError, ClientSession, ClientTimeout

from .const import REQUEST_TIMEOUT_SECONDS
from .errors import AuthError, HaasError, InvalidBackendURL, ProtocolError
from .models import EventPage, Snapshot

_MAX_BYTES = 16 * 1024 * 1024


def normalize_backend_url(value: str) -> str:
    """Validate a configured HTTP(S) origin before sending a credential."""
    try:
        parsed = urlsplit(value)
        port = parsed.port
    except ValueError:
        raise InvalidBackendURL from None
    if (
        parsed.scheme not in {"http", "https"}
        or not parsed.hostname
        or port == 0
        or parsed.username is not None
        or parsed.password is not None
        or parsed.path not in {"", "/"}
        or parsed.query
        or parsed.fragment
        or any(character.isspace() for character in value)
        or "\\" in value
    ):
        raise InvalidBackendURL
    return f"{parsed.scheme}://{parsed.netloc}"


def valid_token(value: object) -> bool:
    """Reject empty or non-printable header credentials."""
    return (
        isinstance(value, str)
        and 0 < len(value) <= 512
        and all(33 <= ord(character) <= 126 for character in value)
    )


class HaasClient:
    """Use HA's shared session without following redirects with a token."""

    def __init__(self, session: ClientSession, url: str, token: str) -> None:
        if not valid_token(token):
            raise AuthError
        self._session = session
        self._url = normalize_backend_url(url)
        self._headers = {
            "Authorization": f"Bearer {token}",
            "Accept": "application/json",
        }

    async def async_snapshot(self) -> Snapshot:
        """Get the current fleet."""
        return Snapshot.parse(await self._async_get("/v1/telemetry"))

    async def async_events(self, cursor: str | None) -> EventPage:
        """Get recent buffered events or continue from the retained cursor."""
        query = {"limit": "100"}
        if cursor is not None:
            query["after"] = cursor
        return EventPage.parse(await self._async_get("/v1/telemetry/events", query))

    async def _async_get(
        self, path: str, params: dict[str, str] | None = None
    ) -> object:
        try:
            async with self._session.get(
                f"{self._url}{path}",
                params=params,
                headers=self._headers,
                allow_redirects=False,
                timeout=ClientTimeout(total=REQUEST_TIMEOUT_SECONDS),
            ) as response:
                if response.status in {401, 403}:
                    raise AuthError
                if response.status != 200:
                    raise HaasError
                body = bytearray()
                async for chunk in response.content.iter_chunked(16 * 1024):
                    body.extend(chunk)
                    if len(body) > _MAX_BYTES:
                        raise ProtocolError
            return json.loads(body)
        except TimeoutError, ClientError, UnicodeError, json.JSONDecodeError:
            raise HaasError from None
