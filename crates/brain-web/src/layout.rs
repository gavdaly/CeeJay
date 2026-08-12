use std::fmt::Write as _;

pub struct NavItem {
    pub key: &'static str,
    pub label: &'static str,
    pub path: &'static str,
}

pub const NAV_ITEMS: &[NavItem] = &[
    NavItem {
        key: "home",
        label: "Home",
        path: "/",
    },
    NavItem {
        key: "search",
        label: "Search",
        path: "/search",
    },
    NavItem {
        key: "photos",
        label: "Photos",
        path: "/photos",
    },
    NavItem {
        key: "documents",
        label: "Documents",
        path: "/documents",
    },
    NavItem {
        key: "contacts",
        label: "Contacts",
        path: "/contacts",
    },
    NavItem {
        key: "finance",
        label: "Finance",
        path: "/finance",
    },
    NavItem {
        key: "upload",
        label: "Upload",
        path: "/upload",
    },
];

pub fn render_layout(app_name: &str, active: &str, title: &str, content: &str) -> String {
    let mut nav = String::new();
    for item in NAV_ITEMS {
        let class = if item.key == active {
            " class=\"active\""
        } else {
            ""
        };
        let _ = write!(
            nav,
            "<li{class}><a href=\"{path}\">{label}</a></li>",
            class = class,
            path = item.path,
            label = item.label
        );
    }

    format!(
        "<!DOCTYPE html>\n\
         <html lang=\"en\">\n\
         <head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title} · {app_name}</title>\n\
         <link rel=\"stylesheet\" href=\"/static/style.css\">\n\
         <script src=\"/static/htmx.min.js\" defer></script>\n\
         </head>\n\
         <body>\n\
         <header class=\"topbar\">\n\
         <div class=\"brand\"><a href=\"/\">{app_name}</a></div>\n\
         <nav>\n\
         <ul>{nav}</ul>\n\
         </nav>\n\
         </header>\n\
         <main class=\"container\">\n\
         {content}\n\
         </main>\n\
         <footer class=\"footer\">\n\
         {app_name} · local-first · your data stays on this machine\n\
         </footer>\n\
         </body>\n\
         </html>\n"
    )
}

pub fn page(app_name: &str, active: &str, title: &str, content: &str) -> String {
    render_layout(app_name, active, title, content)
}
