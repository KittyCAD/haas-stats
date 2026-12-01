"""Pair a discovered Home Assistant app or a standalone collector."""

import asyncio
from uuid import UUID

import probatio as vol
from aiohttp import ClientError
from homeassistant.config_entries import SOURCE_REAUTH, ConfigFlow, ConfigFlowResult
from homeassistant.helpers.aiohttp_client import async_get_clientsession
from homeassistant.helpers.hassio import is_hassio
from homeassistant.helpers.selector import (
    TextSelector,
    TextSelectorConfig,
    TextSelectorType,
)
from homeassistant.helpers.service_info.hassio import HassioServiceInfo
from homeassistant.util.json import JsonObjectType

from .client import HaasClient, normalize_backend_url, valid_token
from .const import (
    CONF_ADDON_SLUG,
    CONF_BACKEND_URL,
    CONF_TOKEN,
    DOMAIN,
    REQUEST_TIMEOUT_SECONDS,
)
from .errors import AuthError, HaasError, InvalidBackendURL


class HaasStatsConfigFlow(ConfigFlow, domain=DOMAIN):
    """Keep collector pairing in native Devices & services."""

    VERSION = 1

    def __init__(self) -> None:
        self._discovered: dict[str, str] | None = None

    async def async_step_user(
        self, user_input: JsonObjectType | None = None
    ) -> ConfigFlowResult:
        if self._async_current_entries():
            return self.async_abort(reason="single_instance_allowed")
        return self.async_show_menu(step_id="user", menu_options=["app", "standalone"])

    async def async_step_app(
        self, user_input: JsonObjectType | None = None
    ) -> ConfigFlowResult:
        reason = "supervisor_required"
        if is_hassio(self.hass):
            from aiohasupervisor import SupervisorError
            from homeassistant.components.hassio import get_supervisor_client

            try:
                async with asyncio.timeout(REQUEST_TIMEOUT_SECONDS):
                    discovered = await get_supervisor_client(self.hass).discovery.list()
            except SupervisorError, ClientError, TimeoutError:
                reason = "supervisor_unavailable"
            else:
                reauth_slug = (
                    self._get_reauth_entry().data.get(CONF_ADDON_SLUG)
                    if self.source == SOURCE_REAUTH
                    else None
                )
                matches = [
                    service
                    for service in discovered
                    if service.service == DOMAIN
                    and (reauth_slug is None or service.addon == reauth_slug)
                ]
                if len(matches) == 1:
                    service = matches[0]
                    return await self.async_step_hassio(
                        HassioServiceInfo(
                            config=service.config,
                            name="Haas Stats",
                            slug=service.addon,
                            uuid=service.uuid.hex,
                        )
                    )
                reason = "multiple_apps" if matches else "app_not_found"
        return self.async_show_form(
            step_id="app", data_schema=vol.Schema({}), errors={"base": reason}
        )

    async def async_step_hassio(
        self, discovery_info: HassioServiceInfo
    ) -> ConfigFlowResult:
        if not isinstance(discovery_info, HassioServiceInfo):
            return self.async_abort(reason="invalid_discovery")
        config = discovery_info.config
        if not isinstance(config, dict):
            return self.async_abort(reason="invalid_discovery")
        backend_url, token = config.get(CONF_BACKEND_URL), config.get(CONF_TOKEN)
        slug = discovery_info.slug
        if not isinstance(backend_url, str) or not valid_token(token) or not slug:
            return self.async_abort(reason="invalid_discovery")
        try:
            unique_id = UUID(discovery_info.uuid).hex
            backend_url = normalize_backend_url(backend_url)
        except ValueError, TypeError, AttributeError:
            return self.async_abort(reason="invalid_discovery")
        await self.async_set_unique_id(unique_id)
        if self.source == SOURCE_REAUTH:
            self._abort_if_unique_id_mismatch()
        else:
            self._abort_if_unique_id_configured()
            if self._async_current_entries():
                return self.async_abort(reason="single_instance_allowed")
        self._discovered = {
            CONF_BACKEND_URL: backend_url,
            CONF_TOKEN: token,
            CONF_ADDON_SLUG: slug,
        }
        self.context["title_placeholders"] = {"name": "Haas Stats"}
        return await self.async_step_hassio_confirm()

    async def async_step_hassio_confirm(
        self, user_input: JsonObjectType | None = None
    ) -> ConfigFlowResult:
        if self._discovered is None:
            return self.async_abort(reason="invalid_discovery")
        errors = {}
        if user_input is not None:
            error = await self._validate(self._discovered)
            if error:
                errors["base"] = error
            elif self.source == SOURCE_REAUTH:
                return self.async_update_reload_and_abort(
                    self._get_reauth_entry(), data_updates=self._discovered
                )
            else:
                return self.async_create_entry(
                    title="Haas Stats", data=self._discovered
                )
        return self.async_show_form(
            step_id="hassio_confirm", data_schema=vol.Schema({}), errors=errors
        )

    async def async_step_standalone(
        self, user_input: dict[str, str] | None = None
    ) -> ConfigFlowResult:
        return await self._standalone("standalone", user_input)

    async def async_step_reauth(self, entry_data: JsonObjectType) -> ConfigFlowResult:
        if self._get_reauth_entry().data.get(CONF_ADDON_SLUG):
            return await self.async_step_app()
        return await self.async_step_reauth_confirm()

    async def async_step_reauth_confirm(
        self, user_input: dict[str, str] | None = None
    ) -> ConfigFlowResult:
        return await self._standalone("reauth_confirm", user_input)

    async def async_step_reconfigure(
        self, user_input: dict[str, str] | None = None
    ) -> ConfigFlowResult:
        if self._get_reconfigure_entry().data.get(CONF_ADDON_SLUG):
            return self.async_abort(reason="app_managed")
        return await self._standalone("reconfigure", user_input)

    async def _standalone(
        self, step: str, user_input: dict[str, str] | None
    ) -> ConfigFlowResult:
        entry = {
            "reauth_confirm": self._get_reauth_entry,
            "reconfigure": self._get_reconfigure_entry,
        }.get(step)
        errors = {}
        if user_input is not None:
            error = await self._validate(user_input)
            if error:
                errors[CONF_BACKEND_URL if error == "invalid_url" else "base"] = error
            else:
                data = {
                    CONF_BACKEND_URL: normalize_backend_url(
                        user_input[CONF_BACKEND_URL]
                    ),
                    CONF_TOKEN: user_input[CONF_TOKEN],
                }
                if entry is not None:
                    return self.async_update_reload_and_abort(
                        entry(), data_updates=data
                    )
                if self._async_current_entries():
                    return self.async_abort(reason="single_instance_allowed")
                return self.async_create_entry(title="Haas Stats", data=data)
        schema = self.add_suggested_values_to_schema(
            vol.Schema(
                {
                    vol.Required(CONF_BACKEND_URL): TextSelector(),
                    vol.Required(CONF_TOKEN): TextSelector(
                        TextSelectorConfig(type=TextSelectorType.PASSWORD)
                    ),
                }
            ),
            {CONF_BACKEND_URL: entry().data[CONF_BACKEND_URL]} if entry else {},
        )
        return self.async_show_form(step_id=step, data_schema=schema, errors=errors)

    async def _validate(self, values: dict[str, str]) -> str | None:
        try:
            client = HaasClient(
                async_get_clientsession(self.hass),
                values[CONF_BACKEND_URL],
                values[CONF_TOKEN],
            )
            await client.async_snapshot()
        except InvalidBackendURL:
            return "invalid_url"
        except AuthError:
            return "invalid_auth"
        except HaasError:
            return "cannot_connect"
        return None
