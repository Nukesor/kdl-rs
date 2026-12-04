use std::{
    fs::read_to_string,
    iter::repeat_n,
    path::{Path, PathBuf},
};

use ec4rs::property::{IndentSize, IndentStyle, TabWidth};
use kdl::{FormatConfig, KdlDocument};

use crate::{error::KdlFmtError, kdl::parse_kdl};

#[derive(Debug, Clone)]
pub struct KdlFmtConfig {
    from_kdlfmt_file: bool,
    pub indent: String,
    pub use_tabs: bool,
}

impl Default for KdlFmtConfig {
    fn default() -> Self {
        Self {
            from_kdlfmt_file: false,
            indent: FormatConfig::default().indent.to_string(),
            use_tabs: false,
        }
    }
}

impl KdlFmtConfig {
    /// The name of the default kdlfmt config file.
    pub const FILENAME: &str = "kdlfmt.kdl";

    /// The name of the node that sets the indentation width.
    pub const INDENT_SIZE_KEY: &str = "indent_size";

    /// The name of the node that configures whether to use tabs for indentation.
    pub const USE_TABS_KEY: &str = "use_tabs";

    fn parse_config(config: &str) -> miette::Result<KdlDocument> {
        parse_kdl(config, None).map(|(doc, _version)| doc)
    }

    /// Attempts to load a [`KdlFmtConfig`] from a given path.
    ///
    /// If no path is specified, we fall back to the expecte default config name in the current
    /// directory.
    pub fn load(path: Option<&PathBuf>) -> Result<Self, KdlFmtError> {
        let mut config = Self::default();

        // An explicitly provided config path must be readable.
        // Without one, the config in the current directory is used if it exists.
        let config_result = match path {
            Some(path) => Some(read_to_string(path).map_err(|source| KdlFmtError::IoPath {
                path: path.into(),
                context: "reading config file".into(),
                source,
            })?),
            None => read_to_string(Self::FILENAME).ok(),
        };

        // Early return in case no config could be found.
        let Some(config_str) = config_result else {
            return Ok(config);
        };

        // TODO: custom parse error
        let doc = Self::parse_config(&config_str)
            .map_err(|report| KdlFmtError::ParseKdl { path: None, report })?;

        if doc
            .get_arg(Self::USE_TABS_KEY)
            .and_then(kdl::KdlValue::as_bool)
            == Some(true)
        {
            config.use_tabs = true;
            config.indent = Self::get_indent(1, true);
            config.from_kdlfmt_file = true;
        }

        if let Some(indent_size) = doc
            .get_arg(Self::INDENT_SIZE_KEY)
            .and_then(kdl::KdlValue::as_integer)
        {
            config.indent = Self::get_indent(indent_size.max(1) as usize, config.use_tabs);
            config.from_kdlfmt_file = true;
        }

        Ok(config)
    }

    /// Return the indentation prefix for a given width and type.
    pub fn get_indent(indent: usize, use_tabs: bool) -> String {
        let char = if use_tabs { '\t' } else { ' ' };
        repeat_n(char, indent).collect()
    }

    /// Return the config that applies for a file at the given `path`.
    ///
    /// If no kdlfmt file is found, we attempt to fall back to an `EditorConfig`. If one is found,
    /// a default config is created and the following properties are deduced from the editorconfig:
    ///
    /// - `indent_style`
    /// - `indent_size`
    /// - `tab_width`
    pub fn get_editorconfig_or_default(&self, path: &Path) -> Self {
        // If this config was created from a kdlconfig, always use that config.
        // TODO: We should consider whether we would want to overwrite variables that aren't specified in
        //  the config with values from an editorconfig.
        if self.from_kdlfmt_file {
            return self.clone();
        }

        // Return early if no editorconfig can be found.
        let Ok(mut properties) = ec4rs::properties_of(path) else {
            return self.clone();
        };

        properties.use_fallbacks();
        let use_tabs = properties
            .get::<IndentStyle>()
            .is_ok_and(|indent_style| matches!(indent_style, IndentStyle::Tabs));

        let indent_size = match properties.get::<IndentSize>() {
            Ok(IndentSize::Value(size)) => size,
            // IN case of `indent_size = tab` defer to `tab_width`.
            Ok(IndentSize::UseTabWidth) => match properties.get::<TabWidth>() {
                Ok(TabWidth::Value(width)) => width,
                _ => 1,
            },
            // No indent size is configured.
            // In the case of tabs, default to `1`
            Err(_) if use_tabs => 1,
            Err(_) => self.indent.len(),
        };

        let indent = Self::get_indent(indent_size, use_tabs);

        Self {
            use_tabs,
            indent,
            from_kdlfmt_file: false,
        }
    }

    pub fn get_formatter_config(&self) -> FormatConfig<'_> {
        FormatConfig::builder().indent(&self.indent).build()
    }
}
