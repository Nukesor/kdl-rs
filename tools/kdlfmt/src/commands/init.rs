use std::{fs, path::Path};

use kdl::{FormatConfig, KdlEntry, KdlNode, KdlValue};

use crate::{cli::InitCommandArguments, config::KdlFmtConfig, error::KdlFmtError, kdl::format_kdl};

pub fn run(args: &InitCommandArguments) -> Result<(), KdlFmtError> {
    let config_path = Path::new(KdlFmtConfig::FILENAME);

    if !args.force
        && config_path
            .try_exists()
            .map_err(|source| KdlFmtError::IoPath {
                path: config_path.into(),
                context: "checking for an existing config file".into(),
                source,
            })?
    {
        return Err(KdlFmtError::ConfigAlreadyExist);
    }

    let config = KdlFmtConfig::default();

    let mut doc = kdl::KdlDocument::new();

    let mut indent_size_node = KdlNode::new(KdlFmtConfig::INDENT_SIZE_KEY);
    indent_size_node.push(KdlEntry::from(KdlValue::Integer(
        config.indent.len() as i128
    )));
    doc.nodes_mut().push(indent_size_node);

    let mut use_tab_node = KdlNode::new(KdlFmtConfig::USE_TABS_KEY);
    use_tab_node.push(KdlEntry::from(KdlValue::Bool(config.use_tabs)));
    doc.nodes_mut().push(use_tab_node);

    let format_config = FormatConfig::builder().indent(&config.indent).build();

    let doc = format_kdl(doc, &format_config, args.kdl_version.unwrap_or_default());

    fs::write(config_path, &doc).map_err(|source| KdlFmtError::IoPath {
        path: config_path.into(),
        context: "writing config file".into(),
        source,
    })
}
