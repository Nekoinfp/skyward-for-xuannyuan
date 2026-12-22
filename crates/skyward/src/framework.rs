//! The description of what the phone's hardware services are, brought down to
//! what a recovery's own reader knows.
//!
//! A description that names a version the reader does not know is not read
//! alone: the reader drops every description there is, so no service registers
//! at all and the data partition never opens. That is why this is kept out of
//! the phone-only module: what it does is plain text, and it is worth a test
//! that runs.

/// The oldest version a description can name, which every reader knows.
const OLDEST_VERSION: &str = "1.0";

/// The description `text` said as a framework's, and naming no version but
/// the oldest: a recovery has no framework of its own, and its reader knows
/// only the oldest version.
pub fn as_framework(text: &str) -> String {
    let text = text.replace("type=\"device\"", "type=\"framework\"").replace("type='device'", "type='framework'");
    oldest_version(&text)
}

/// The text with the version on its `<manifest ...>` line made
/// [`OLDEST_VERSION`], or as it is when it names that version already or names
/// none.
fn oldest_version(text: &str) -> String {
    const SAID: &str = "version=";
    let Some(start) = text.find("<manifest") else { return text.to_string() };
    let Some(element) = text[start..].split_once('>').map(|(element, _)| element) else { return text.to_string() };
    let Some(at) = element.find(SAID) else { return text.to_string() };
    let rest = &element[at + SAID.len()..];
    let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { return text.to_string() };
    let Some(end) = rest[1..].find(quote).map(|e| e + 1) else { return text.to_string() };
    if rest[1..end] == *OLDEST_VERSION {
        return text.to_string();
    }
    let from = start + at;
    let to = start + at + SAID.len() + end + 1;
    format!("{}version={quote}{OLDEST_VERSION}{quote}{}", &text[..from], &text[to..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_is_brought_down_to_the_oldest_version() {
        let said = as_framework("<?xml version=\"1.0\"?>\n<manifest version=\"2.0\" type=\"device\">\n</manifest>\n");
        assert!(said.contains("version=\"1.0\""), "the version is brought down: {said}");
        assert!(said.contains("type=\"framework\""), "and it is said as a framework's: {said}");
        assert!(!said.contains("type=\"device\""), "{said}");
        // The xml declaration's own version is not the manifest's.
        assert!(said.starts_with("<?xml version=\"1.0\"?>"), "{said}");
    }

    #[test]
    fn a_description_that_names_the_oldest_version_is_left_as_it_is() {
        let said = "<manifest version=\"1.0\" type=\"device\">\n</manifest>\n";
        assert_eq!(as_framework(said), "<manifest version=\"1.0\" type=\"framework\">\n</manifest>\n");
    }

    #[test]
    fn a_description_that_names_no_version_is_left_alone() {
        let said = "<manifest type=\"device\">\n</manifest>\n";
        assert_eq!(as_framework(said), "<manifest type=\"framework\">\n</manifest>\n");
        assert_eq!(as_framework("not a manifest at all"), "not a manifest at all");
    }

    #[test]
    fn a_description_in_single_quotes_is_brought_down_too() {
        let said = as_framework("<manifest version='2.0' type='device'>\n</manifest>\n");
        assert!(said.contains("version='1.0'"), "{said}");
        assert!(said.contains("type='framework'"), "{said}");
    }
}
