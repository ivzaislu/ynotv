//! Surface ownership options cannot be changed through the generic property API.
pub fn is_embedding_option(name: &str) -> bool {
    let option = name
        .strip_prefix("options/")
        .or_else(|| name.strip_prefix("file-local-options/"))
        .unwrap_or(name);
    matches!(
        option.split('/').next().unwrap_or(""),
        "wid" | "vo" | "gpu-api" | "gpu-context" | "force-window" | "android-surface-size"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_direct_and_option_aliases_including_list_entries() {
        for name in [
            "wid",
            "vo",
            "gpu-api",
            "gpu-context",
            "force-window",
            "android-surface-size",
        ] {
            assert!(is_embedding_option(name));
            assert!(is_embedding_option(&format!("options/{name}")));
            assert!(is_embedding_option(&format!("file-local-options/{name}")));
        }
        assert!(is_embedding_option("options/vo/0"));
    }

    #[test]
    fn keeps_non_embedding_player_properties_available() {
        for name in [
            "volume",
            "aid",
            "sid",
            "hwdec",
            "vf",
            "af",
            "options/sub-scale",
            "metadata/wid",
        ] {
            assert!(!is_embedding_option(name), "{name}");
        }
    }
}
