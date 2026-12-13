//! How the service worker (`sw.rs`) answers each request, a translation of v1's `src/sw/routes.ts`:
//! plain functions, tested natively. Addresses come in already split into their origin and path,
//! which the worker reads with the browser's `URL`.

const PREFIX: &str = "statlab-";

/// The cache of one build of the app: the page, its scripts, styles, fonts and icons.
pub fn app_cache_name(version: &str) -> String {
    format!("{PREFIX}app-{version}")
}

/// StatLab caches that are not in `keep`, to delete once a new build takes over: older builds', and
/// the Python engine's (`statlab-engine-<version>`), kept until the app stopped using Python (M1).
pub fn stale_caches(names: &[String], keep: &[String]) -> Vec<String> {
    names.iter().filter(|name| name.starts_with(PREFIX) && !keep.contains(name)).cloned().collect()
}

/// How to answer a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// A visit to the app: answer with the cached page.
    App,
    /// A file of this build: answer from the cache.
    Precache,
    /// Leave it to the browser.
    Network,
}

/// A request, with its address split as `URL` splits it.
pub struct Request<'a> {
    pub origin: &'a str,
    pub path: &'a str,
    pub mode: &'a str,
    pub method: &'a str,
}

/// `origin`: the worker's own; `precached`: the paths of the files cached at install, with the page
/// as "/".
pub fn strategy_for(request: &Request, origin: &str, precached: &[String]) -> Strategy {
    if request.method != "GET" || request.origin != origin {
        return Strategy::Network;
    }
    if request.mode == "navigate" {
        return if is_app_path(request.path) { Strategy::App } else { Strategy::Network };
    }
    if precached.iter().any(|path| path == request.path) { Strategy::Precache } else { Strategy::Network }
}

/// The app's page; everything else on the site (the articles, the examples' reports) is a plain page.
fn is_app_path(path: &str) -> bool {
    path == "/" || path == "/index.html"
}

/// Whether a new build that is waiting may take over when an app page that has just opened asks it
/// to, given the site's open windows (origin and path): only when that page is the app's only
/// window, since taking over reloads every app window and could interrupt someone's work.
pub fn may_take_over(windows: &[(String, String)], origin: &str) -> bool {
    windows.iter().filter(|(window_origin, path)| window_origin == origin && is_app_path(path)).count() <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "https://statlab.cc";

    /// An address split as `URL` splits it: the origin, and the path without its query.
    fn split(address: &str) -> (String, String) {
        let after_scheme = address.find("://").map_or(0, |at| at + 3);
        let path_at = address[after_scheme..].find('/').map_or(address.len(), |at| after_scheme + at);
        let path = address[path_at..].split(['?', '#']).next().unwrap_or("/");
        (address[..path_at].to_owned(), if path.is_empty() { "/".to_owned() } else { path.to_owned() })
    }

    fn route(path: &str, mode: &str, method: &str, origin: &str) -> Strategy {
        let (origin, path) = split(&format!("{origin}{path}"));
        let precached = ["/", "/assets/index-abc.js", "/favicon.svg"].map(String::from);
        strategy_for(&Request { origin: &origin, path: &path, mode, method }, ORIGIN, &precached)
    }

    fn get(path: &str, mode: &str) -> Strategy {
        route(path, mode, "GET", ORIGIN)
    }

    #[test]
    fn serves_the_cached_app_for_a_visit_to_the_home_page_with_or_without_a_query() {
        assert_eq!(get("/", "navigate"), Strategy::App);
        assert_eq!(get("/?utm_source=chat", "navigate"), Strategy::App);
        assert_eq!(get("/index.html", "navigate"), Strategy::App);
    }

    #[test]
    fn leaves_other_pages_such_as_the_articles_to_the_network() {
        assert_eq!(get("/learn/spc-explained/", "navigate"), Strategy::Network);
        assert_eq!(get("/es/aprende/", "navigate"), Strategy::Network);
    }

    #[test]
    fn serves_precached_files_from_the_cache() {
        assert_eq!(get("/assets/index-abc.js", "cors"), Strategy::Precache);
        assert_eq!(get("/favicon.svg", "no-cors"), Strategy::Precache);
    }

    #[test]
    fn leaves_the_python_engine_of_older_builds_to_the_network_which_no_longer_serves_it() {
        assert_eq!(get("/pyodide/314.0.8/pyodide.asm.wasm", "cors"), Strategy::Network);
    }

    #[test]
    fn does_not_touch_other_requests() {
        assert_eq!(route("/assets/index-abc.js", "cors", "POST", ORIGIN), Strategy::Network);
        assert_eq!(route("/assets/index-abc.js", "cors", "GET", "https://example.com"), Strategy::Network);
        assert_eq!(get("/sw.js", "cors"), Strategy::Network);
        assert_eq!(get("/og-image.jpg", "cors"), Strategy::Network);
    }

    #[test]
    fn names_one_cache_per_app_build() {
        assert_eq!(app_cache_name("1a2b"), "statlab-app-1a2b");
    }

    #[test]
    fn finds_the_caches_an_update_leaves_behind_the_python_engines_among_them_and_only_statlab_ones() {
        let names = ["statlab-app-old", "statlab-app-new", "statlab-engine-314.0.8", "other"].map(String::from);
        assert_eq!(stale_caches(&names, &[app_cache_name("new")]), ["statlab-app-old", "statlab-engine-314.0.8"]);
    }

    fn windows(addresses: &[&str]) -> Vec<(String, String)> {
        addresses.iter().map(|address| split(address)).collect()
    }

    #[test]
    fn lets_a_waiting_build_take_over_from_the_app_page_that_just_opened_when_it_is_the_only_one() {
        assert!(may_take_over(&windows(&["https://statlab.cc/"]), ORIGIN));
        let open = [
            "https://statlab.cc/?utm_source=home-screen",
            "https://statlab.cc/learn/spc-explained/",
            "https://statlab.cc/examples/en/shaft-diameters.html",
        ];
        assert!(may_take_over(&windows(&open), ORIGIN));
    }

    #[test]
    fn waits_while_another_app_window_is_open_where_reloading_could_interrupt_work() {
        assert!(!may_take_over(&windows(&["https://statlab.cc/", "https://statlab.cc/index.html"]), ORIGIN));
        assert!(!may_take_over(&windows(&["https://statlab.cc/", "https://statlab.cc/"]), ORIGIN));
    }
}
