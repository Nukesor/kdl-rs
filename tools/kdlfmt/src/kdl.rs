use kdl::KdlDocument;

use crate::cli::KdlVersion;

/// Parse the given string as a KDL document and return it together with the detected/specified version.
///
/// Without an explicit `version`, the input is parsed as v2 first, with v1 as a fallback.
/// If both fail, the v2 error is returned, since v2 is the default version.
pub fn parse_kdl(
    input: &str,
    version: Option<KdlVersion>,
) -> miette::Result<(KdlDocument, KdlVersion)> {
    match version {
        Some(KdlVersion::V1) => Ok((KdlDocument::parse_v1(input)?, KdlVersion::V1)),
        Some(KdlVersion::V2) => Ok((KdlDocument::parse_v2(input)?, KdlVersion::V2)),
        // Try to parse as v2
        None => match KdlDocument::parse_v2(input) {
            Ok(v2) => Ok((v2, KdlVersion::V2)),
            // Try v1 as fallback
            Err(v2_error) => match KdlDocument::parse_v1(input) {
                Ok(v1) => Ok((v1, KdlVersion::V1)),
                // Return v2 error if both fail
                Err(_) => Err(v2_error.into()),
            },
        },
    }
}

pub fn format_kdl(
    mut input: KdlDocument,
    format_config: &kdl::FormatConfig,
    version: KdlVersion,
) -> String {
    input.autoformat_config(format_config);

    if KdlVersion::V1 == version {
        input.ensure_v1();
    } else {
        input.ensure_v2();
    }

    input.to_string()
}

#[cfg(test)]
mod test {
    use kdl::FormatConfig;

    use super::parse_kdl;
    use crate::{cli::KdlVersion, kdl::format_kdl};

    #[test]
    fn it_should_be_reversible() {
        let input = r#"world {
    child "1"
    child "2"
}
"#;

        let (doc, version) = parse_kdl(input, Some(KdlVersion::V1)).expect("it to parse valid kdl");

        let formatted = format_kdl(doc, &FormatConfig::default(), version);

        assert_eq!(input, formatted);
    }
}
