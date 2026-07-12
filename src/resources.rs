use actix_web::{
    http::header::{CacheControl, CacheDirective, ContentType},
    HttpResponse,
};
use std::{include_bytes, include_str};

const INDEX_HTML: &str = include_str!("../public/index.html");
const TOOLS_HTML: &str = include_str!("../public/tools.html");
const ABOUT_HTML: &str = include_str!("../public/about.html");
const PROJECTS_HTML: &str = include_str!("../public/projects.html");
const MISCELLANEOUS_HTML: &str = include_str!("../public/misc.html");
const BASE64_HTML: &str = include_str!("../public/base64.html");
const TIMESTAMP_HTML: &str = include_str!("../public/timestamp.html");
const KEYS_HTML: &str = include_str!("../public/keys.html");
const APP_SUPPORT_HTML: &str = include_str!("../public/support.html");

const MINESWEEPER_HTML: &str = include_str!("../public/minesweeper.html");
const SNAKE_HTML: &str = include_str!("../public/snake.html");
const ENVIRONMENT_CYCLES_HTML: &str = include_str!("../public/ec.html");
const PRIVACY_HTML: &str = include_str!("../public/privacy.html");
const COOKIES_HTML: &str = include_str!("../public/cookies.html");
const TOS_HTML: &str = include_str!("../public/tos.html");
const WORDLE_JS: &str = include_str!("../public/wordle.min.js");
const ROBOTS_TXT: &str = include_str!("../public/robots.txt");
const SITEMAP_XML: &str = include_str!("../public/sitemap.xml");

const NOT_FOUND_HTML: &str = include_str!("../public/404.html");

// icons aren't utf8 so it needs include bytes instead
const ANDROID_CHROME_192: &[u8] = include_bytes!("../public/android-chrome-192x192.png");
// const ANDROID_CHROME_512: &[u8] = include_bytes!("../public/android-chrome-512x512.png");
const APPLE_TOUCH_ICON: &[u8] = include_bytes!("../public/apple-touch-icon.png");
const FAVICON_16: &[u8] = include_bytes!("../public/favicon-16x16.png");
const FAVICON_32: &[u8] = include_bytes!("../public/favicon-32x32.png");
const FAVICON_ICO: &[u8] = include_bytes!("../public/favicon.ico");

pub async fn static_index(/*req: HttpRequest*/) -> HttpResponse {
    // redirect requests not to port 443 (port 80) to 443
    /*match req.app_config().local_addr().port() {
        443 => {*/
            HttpResponse::Ok()
                .content_type(ContentType::html())
                .insert_header(CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(864000u32)]))
                .body(INDEX_HTML)
        /*}
        _ => {
            HttpResponse::PermanentRedirect()
                .append_header(("location", format!("https://{}", env::var("HOSTNAME").unwrap_or_else(|_| "localhost".to_string()))))
                .finish()
        }
    } */
}

pub async fn static_tools() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(TOOLS_HTML)
}

pub async fn static_about() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(ABOUT_HTML)
}

pub async fn static_projects() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(PROJECTS_HTML)
}

pub async fn static_miscellaneous() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(MISCELLANEOUS_HTML)
}

pub async fn static_base64() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(BASE64_HTML)
}

pub async fn static_timestamp() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(TIMESTAMP_HTML)
}

pub async fn static_keys() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(KEYS_HTML)
}

pub async fn static_support() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(APP_SUPPORT_HTML)
}


pub async fn static_minesweeper() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(MINESWEEPER_HTML)
}

pub async fn static_snake() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(SNAKE_HTML)
}

pub async fn static_environmental_cycles() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(ENVIRONMENT_CYCLES_HTML)
}

pub async fn static_privacy() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(PRIVACY_HTML)
}

pub async fn static_cookies() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(COOKIES_HTML)
}

pub async fn static_tos() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(TOS_HTML)
}

pub async fn static_wordle_js() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::html()).body(WORDLE_JS)
}

pub async fn static_robots_txt() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::plaintext()).body(ROBOTS_TXT)
}

pub async fn static_sitemap_xml() -> HttpResponse {
    HttpResponse::Ok().content_type(ContentType::xml()).body(SITEMAP_XML)
}

pub async fn static_not_found() -> HttpResponse {
    HttpResponse::NotFound()
        .content_type(ContentType::html())
        .insert_header(("Cache-Control", "no-store"))
        .body(NOT_FOUND_HTML)
}

// serve static favicons
pub async fn static_android_chrome_192() -> HttpResponse {
    HttpResponse::Ok()
        .append_header(("Content-Type", "image/png"))
        .insert_header(CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(4838400u32)]))
        .body(ANDROID_CHROME_192)
}

pub async fn static_apple_touch_icon() -> HttpResponse {
    HttpResponse::Ok()
        .append_header(("Content-Type", "image/png"))
        .insert_header(CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(4838400u32)]))
        .body(APPLE_TOUCH_ICON)
}

pub async fn static_favicon_16() -> HttpResponse {
    HttpResponse::Ok()
        .append_header(("Content-Type", "image/png"))
        .insert_header(CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(4838400u32)]))
        .body(FAVICON_16)
}

pub async fn static_favicon_32() -> HttpResponse {
    HttpResponse::Ok()
        .append_header(("Content-Type", "image/png"))
        .insert_header(CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(4838400u32)]))
        .body(FAVICON_32)
}

pub async fn static_favicon() -> HttpResponse {
    HttpResponse::Ok()
        .append_header(("Content-Type", "image/x-icon"))
        .insert_header(CacheControl(vec![CacheDirective::Public, CacheDirective::MaxAge(4838400u32)]))
        .body(FAVICON_ICO)
}
