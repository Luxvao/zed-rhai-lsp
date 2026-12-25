use zed_extension_api::{self as zed, register_extension};

struct RhaiLanguage {}

impl zed::Extension for RhaiLanguage {
    fn new() -> Self
    where
        Self: Sized,
    {
        RhaiLanguage {}
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed_extension_api::LanguageServerId,
        worktree: &zed_extension_api::Worktree,
    ) -> zed_extension_api::Result<zed_extension_api::Command> {
        let path = worktree
            .which("rhai")
            .ok_or("Could not find `rhai` executable in PATH".to_string())?;

        Ok(zed::Command {
            command: path,
            args: vec![
                "lsp".to_string(),
                "stdio".to_string(),
                "--config".to_string(),
                "Rhai.toml".to_string(),
            ],
            env: vec![],
        })
    }
}

register_extension!(RhaiLanguage);
