//! `image` — add or render image files in the terminal (display is feature-gated).

mod add;
pub(crate) mod completion;
pub(crate) mod help;

use super::super::core::spec::{CommandSource, CommandSpec, FlagPolicy, Handler};
use crate::navigator::Navigator;
use anyhow::Result;
use std::path::Path;

#[cfg(feature = "image")]
mod render;

pub(crate) const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "ico", "tiff", "tif", "webp",
];

pub(crate) fn is_image_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| IMAGE_EXTENSIONS.contains(&extension.to_lowercase().as_str()))
}

pub(crate) fn cmd_image(args: &str, nav: &mut Navigator) -> Result<bool> {
    let trimmed = args.trim();
    let head = trimmed.split_whitespace().next().unwrap_or("");
    if head.eq_ignore_ascii_case("add") {
        return add::cmd_image_add(trimmed[head.len()..].trim(), nav);
    }

    #[cfg(feature = "image")]
    {
        render::cmd_image(args, nav)
    }
    #[cfg(not(feature = "image"))]
    {
        crate::output::print_error(&crate::t!("cmd.image_disabled"));
        Ok(false)
    }
}

pub(crate) static SPEC: CommandSpec = CommandSpec {
    name: "image",
    aliases: &["img"],
    help_topic: Some("image"),
    flags: FlagPolicy::HelpIsHelp,
    contextual: true,
    non_contextual_aliases: &[],
    complete: &completion::COMPLETION,
    subcommand_highlight: false,
    source: CommandSource::Builtin,
    run: Handler::Legacy(cmd_image),
};
