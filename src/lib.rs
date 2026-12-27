//! Zed context server extension for PopNow (`@popnow/mcp`).
//!
//! Installs and runs `@popnow/mcp` over stdio using Zed's managed Node.js runtime,
//! bridging Zed's agent panel to `https://api.popnow.ai/api/v1/mcp`.
//!
//! `popnow_api_key` is read strictly from Zed's `ContextServerSettings` and passed
//! to the child process as `POPNOW_API_KEY`.

use schemars::JsonSchema;
use serde::Deserialize;
use std::env;
use zed::settings::ContextServerSettings;
use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};

const PACKAGE_NAME: &str = "@popnow/mcp";
const SERVER_PATH: &str = "node_modules/@popnow/mcp/dist/cli.js";
const API_KEY_ENV_VAR: &str = "POPNOW_API_KEY";
const MCP_URL_ENV_VAR: &str = "POPNOW_MCP_URL";
const KEYS_URL: &str = "https://popnow.ai/api/console/keys";

#[derive(Debug, Deserialize, JsonSchema)]
struct PopNowContextServerSettings {
    /// Your PopNow API key (starts with `sk-popnow-`).
    /// Create a key with an optional spend cap at https://popnow.ai/api/console/keys
    popnow_api_key: String,

    /// Optional override for the PopNow MCP endpoint URL.
    /// Defaults to https://api.popnow.ai/api/v1/mcp when omitted.
    #[serde(default)]
    popnow_mcp_url: Option<String>,
}

struct PopNowExtension;

impl PopNowExtension {
    fn missing_api_key_error(context_server_id: &str, reason: &str) -> String {
        format!(
            "{reason}\n\n\
             Configure your PopNow API key in Zed settings:\n\n\
             {{\n  \
               \"context_servers\": {{\n    \
                 \"{context_server_id}\": {{\n      \
                   \"settings\": {{\n        \
                     \"popnow_api_key\": \"sk-popnow-...\"\n      \
                   }}\n    \
                 }}\n  \
               }}\n\
             }}\n\n\
             Create an API key at {KEYS_URL}"
        )
    }

    fn build_env(
        context_server_id: &str,
        settings_value: Option<serde_json::Value>,
    ) -> Result<Vec<(String, String)>> {
        let Some(settings_value) = settings_value else {
            return Err(Self::missing_api_key_error(
                context_server_id,
                "PopNow MCP server is not configured yet.",
            ));
        };

        let settings: PopNowContextServerSettings = serde_json::from_value(settings_value)
            .map_err(|err| {
                Self::missing_api_key_error(
                    context_server_id,
                    &format!("Invalid settings for PopNow MCP server: {err}."),
                )
            })?;

        let api_key = settings.popnow_api_key.trim().to_string();
        if api_key.is_empty() {
            return Err(Self::missing_api_key_error(
                context_server_id,
                "PopNow MCP server setting `popnow_api_key` is empty.",
            ));
        }

        let mut env_vars = vec![(API_KEY_ENV_VAR.to_string(), api_key)];
        if let Some(url) = settings
            .popnow_mcp_url
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        {
            env_vars.push((MCP_URL_ENV_VAR.to_string(), url));
        }

        Ok(env_vars)
    }
}

impl zed::Extension for PopNowExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let settings = ContextServerSettings::for_project(context_server_id.as_ref(), project)?;
        let env_vars = Self::build_env(context_server_id.as_ref(), settings.settings)?;

        let latest_version = zed::npm_package_latest_version(PACKAGE_NAME)?;
        let installed_version = zed::npm_package_installed_version(PACKAGE_NAME)?;
        if installed_version.as_deref() != Some(latest_version.as_str()) {
            zed::npm_install_package(PACKAGE_NAME, &latest_version)?;
        }

        let node_path = zed::node_binary_path()?;
        let server_path = env::current_dir()
            .map_err(|err| format!("Failed to resolve extension working directory: {err}"))?
            .join(SERVER_PATH)
            .to_string_lossy()
            .to_string();

        Ok(Command {
            command: node_path,
            args: vec![server_path],
            env: env_vars,
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions =
            include_str!("../configuration/installation_instructions.md").to_string();
        let default_settings = include_str!("../configuration/default_settings.jsonc").to_string();
        let settings_schema =
            serde_json::to_string(&schemars::schema_for!(PopNowContextServerSettings))
                .map_err(|err| format!("Failed to serialize PopNow settings schema: {err}"))?;

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings,
            settings_schema,
        }))
    }
}

zed::register_extension!(PopNowExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_env_requires_settings() {
        let err = PopNowExtension::build_env("popnow", None).unwrap_err();
        assert!(err.contains("popnow_api_key"));
        assert!(err.contains(KEYS_URL));
    }

    #[test]
    fn build_env_rejects_blank_key() {
        let value = serde_json::json!({ "popnow_api_key": "   " });
        let err = PopNowExtension::build_env("popnow", Some(value)).unwrap_err();
        assert!(err.contains("empty"));
    }

    #[test]
    fn build_env_extracts_key_and_optional_url() {
        let value = serde_json::json!({
            "popnow_api_key": " sk-popnow-test-123 ",
            "popnow_mcp_url": " https://api.popnow.ai/api/v1/mcp "
        });
        let env_vars = PopNowExtension::build_env("popnow", Some(value)).unwrap();
        assert_eq!(
            env_vars,
            vec![
                (
                    "POPNOW_API_KEY".to_string(),
                    "sk-popnow-test-123".to_string()
                ),
                (
                    "POPNOW_MCP_URL".to_string(),
                    "https://api.popnow.ai/api/v1/mcp".to_string()
                ),
            ]
        );
    }

    #[test]
    fn schema_serializes_cleanly() {
        let schema = serde_json::to_string(&schemars::schema_for!(PopNowContextServerSettings))
            .expect("schema should serialize");
        assert!(schema.contains("popnow_api_key"));
        assert!(schema.contains("popnow_mcp_url"));
    }
}
