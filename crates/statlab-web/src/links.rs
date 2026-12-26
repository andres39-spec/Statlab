//! The app's address with a project to open, `/?open=/examples/en/practice/shafts.statlab`, which
//! the Learn site's exercises and paths link to. Only a project file this site publishes under
//! `/examples/`, by a plain path: never another site's, so a link can't bring in a stranger's file.

/// The project a visit's query asks to open, if it asks for one this site may publish.
pub fn project_to_open(query: &str) -> Option<String> {
    let asked = query.strip_prefix('?').unwrap_or(query).split('&').find_map(|pair| pair.strip_prefix("open="))?;
    let path = asked.replace("%2F", "/").replace("%2f", "/");
    let name = path.strip_prefix("/examples/")?.strip_suffix(".statlab")?;
    let part = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    (path.len() <= 200 && name.split('/').all(part)).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_the_projects_this_site_publishes() {
        let path = "/examples/en/practice/shaft-capability.statlab";
        assert_eq!(project_to_open(&format!("?open={path}")).as_deref(), Some(path));
        assert_eq!(project_to_open("?a=1&open=%2Fexamples%2Fes%2Fdiametros.statlab").as_deref(), Some("/examples/es/diametros.statlab"));
    }

    #[test]
    fn opens_nothing_else() {
        for query in [
            "",
            "?",
            "?open=",
            "?utm_source=chat",
            "?open=https://example.com/examples/a.statlab",
            "?open=//example.com/examples/a.statlab",
            "?open=/examples//example.com/a.statlab",
            "?open=/examples/../ai/a.statlab",
            "?open=/examples/%2e%2e/a.statlab",
            "?open=/examples/a.statlab.html",
            "?open=/examples/a.pdf",
            "?open=/examples/.statlab",
            "?open=\\\\example.com\\a.statlab",
            "?open=javascript:alert(1)",
            "?reopen=/examples/en/a.statlab",
        ] {
            assert_eq!(project_to_open(query), None, "{query}");
        }
    }
}
