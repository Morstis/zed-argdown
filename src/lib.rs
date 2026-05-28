use zed_extension_api::{self as zed, LanguageServerId, Result};

/// Path to the server entry point inside the installed npm package.
/// @argdown/language-server ships its Node.js server at this location.
const SERVER_PATH: &str = "node_modules/@argdown/language-server/dist/server.node.js";
const PACKAGE_NAME: &str = "@argdown/language-server";

struct ArgdownExtension {
    did_find_server: bool,
}

impl zed::Extension for ArgdownExtension {
    fn new() -> Self {
        Self {
            did_find_server: false,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // Check whether we already installed the package this session.
        if !self.did_find_server {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::CheckingForUpdate,
            );

            // Fetch the latest version published to npm.
            let latest_version = zed::npm_package_latest_version(PACKAGE_NAME)?;

            // Only (re-)install if the cached version is out of date.
            let needs_install = match zed::npm_package_installed_version(PACKAGE_NAME) {
                Ok(Some(installed)) => installed != latest_version,
                _ => true,
            };

            if needs_install {
                zed::set_language_server_installation_status(
                    language_server_id,
                    &zed::LanguageServerInstallationStatus::Downloading,
                );
                zed::npm_install_package(PACKAGE_NAME, &latest_version)?;
            }

            self.did_find_server = true;
        }

        // Zed manages its own Node.js runtime; node_binary_path() returns the
        // path to that binary so we don't depend on Node being on the user's PATH.
        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![
                SERVER_PATH.to_string(),
                "--stdio".to_string(),
            ],
            env: vec![],
        })
    }
}

zed::register_extension!(ArgdownExtension);
