//! Discord's own Stable, PTB and Canary installs on Windows, shared by the
//! launcher, `crates/loader` and `crates/runtime-desktop` (which include this
//! file), so all three pick the same install and the same Sunbird home.
//!
//! Discord's updater unpacks each build into `<root>\phoenix-<version>` beside
//! `<root>\Update.exe`, and Phoenix keeps that install's data in
//! `<root>-PhoenixData`, where newer builds (Canary 2.0.101441, not Stable
//! 2.0.101321) move the `<root>\phoenix` that older ones use.

use std::path::{
   Path,
   PathBuf,
};

/// Prefix of the build folders Discord's updater unpacks.
const BUILD_PREFIX: &str = "phoenix-";

/// The version in a build folder's name, `phoenix-2.0.101223`.
pub fn build_version(name: &str) -> Option<Vec<u32>> {
   name
      .strip_prefix(BUILD_PREFIX)?
      .split('.')
      .map(|part| part.parse().ok())
      .collect()
}

/// The channel install holding `build` when Discord's updater manages it.
/// The versioned name and the updater beside it mark one, so a lone folder
/// named like a build is not one.
pub fn root(build: &Path) -> Option<&Path> {
   build_version(build.file_name()?.to_str()?)?;
   build
      .parent()
      .filter(|root| root.join("Update.exe").is_file())
}

/// Phoenix's data folder for `build`, the parent of Sunbird's home.
///
/// The new folder counts only once Discord made it. Sunbird starts first, and
/// when its home is already in the new folder, Discord sets the old one aside
/// as `<root>-PhoenixData.unmerged` with the user's data in it.
pub fn data_dir(build: &Path) -> Option<PathBuf> {
   let root = root(build)?;
   let mut name = root.file_name()?.to_owned();
   name.push("-PhoenixData");
   let moved = root.with_file_name(name);
   Some(if moved.is_dir() {
      moved
   } else {
      root.join("phoenix")
   })
}
