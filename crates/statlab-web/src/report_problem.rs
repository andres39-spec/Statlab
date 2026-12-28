//! Help › Report a problem: the GitHub issue it opens, its text filled in. The pure half, with
//! native tests; the dialog is `ui/report_problem.rs`. Nothing is sent from here: the address opens
//! GitHub's own form, which its reader sends or not.

const NEW_ISSUE: &str = "https://github.com/andres39-spec/Statlab/issues/new";
/// GitHub refuses addresses past about 8,000 characters.
const MAX_ADDRESS: usize = 6000;

/// What a report says: the person's own words, then what helps to find the problem.
pub(crate) fn report(words: &str, details: &str) -> String {
    let words = words.trim();
    if words.is_empty() { details.to_owned() } else { format!("{words}\n\n{details}") }
}

/// GitHub's new-issue form with its title and text filled in, the words cut if they are too long
/// for an address.
pub(crate) fn issue_address(words: &str, details: &str) -> String {
    let title: String = {
        let line = words.trim().lines().next().unwrap_or_default().trim();
        if line.chars().count() > 80 { line.chars().take(79).chain(['…']).collect() } else { line.to_owned() }
    };
    let address = |words: &str| format!("{NEW_ISSUE}?title={}&body={}", encoded(&title), encoded(&report(words, details)));
    let whole = address(words);
    if whole.len() <= MAX_ADDRESS {
        return whole;
    }
    let room = MAX_ADDRESS.saturating_sub(address("…").len());
    let mut used = 0;
    let kept: String = words
        .trim()
        .chars()
        .take_while(|c| {
            used += encoded(c.encode_utf8(&mut [0; 4])).len();
            used <= room
        })
        .collect();
    address(&format!("{kept}…"))
}

/// Text for a query, as `encodeURIComponent` writes it.
fn encoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_in_the_title_and_the_text() {
        let address = issue_address("  The Cpk is off & odd\nI ran it twice. ", "Build: abc");
        assert_eq!(
            address,
            "https://github.com/andres39-spec/Statlab/issues/new?title=The%20Cpk%20is%20off%20%26%20odd&body=The%20Cpk%20is%20off%20%26%20odd%0AI%20ran%20it%20twice.%0A%0ABuild%3A%20abc"
        );
        assert_eq!(issue_address("", "Build: abc"), "https://github.com/andres39-spec/Statlab/issues/new?title=&body=Build%3A%20abc");
    }

    #[test]
    fn keeps_the_address_short_and_the_details_whole() {
        for words in ["ñ".repeat(9000), "a ".repeat(9000), "数".repeat(3000)] {
            let address = issue_address(&words, "Build: abc");
            assert!(address.len() <= MAX_ADDRESS, "{}", address.len());
            assert!(address.len() > MAX_ADDRESS - 20, "{}", address.len());
            assert!(address.ends_with("%E2%80%A6%0A%0ABuild%3A%20abc"));
        }
    }
}
