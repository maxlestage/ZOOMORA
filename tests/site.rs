//! The whole site through Paquets' in-memory client: every page in every language, the
//! PWA, the sitemap, and what the pages must (and must not) contain.

use std::sync::Arc;

use zoomora::i18n::Lang;
use zoomora::routes::{Page, Route};
use zoomora::server::{Site, app};

async fn client() -> paquets::test::TestClient {
    let mut app = app(Arc::new(Site::load(Some("https://zoomora.test".into()))));
    app.security(None);
    app.test().await
}

#[tokio::test]
async fn every_page_answers_in_every_language() {
    let client = client().await;
    for route in Route::all() {
        let res = client.get(&route.path()).await;
        assert_eq!(res.status(), 200, "{}", route.path());
        let html = res.text();
        assert!(
            html.contains(&format!("<html lang=\"{}\"", route.lang.code())),
            "{}",
            route.path()
        );
        assert!(html.contains("rel=\"manifest\""), "{}", route.path());
        assert!(html.contains("class=\"footer\""), "{}", route.path());
        // Every page loads the browser bundle (it holds at least one island).
        assert!(html.contains("<active-island"), "{}", route.path());
        for lang in Lang::ALL {
            assert!(html.contains(&format!("hreflang=\"{}\"", lang.code())));
        }
        let lower = html.to_lowercase();
        assert!(!lower.contains("unity"), "{}", route.path());
    }
}

#[tokio::test]
async fn the_home_page_has_the_demo_and_the_heroes() {
    let client = client().await;
    let html = client.get("/fr/").await.text();
    assert!(html.contains("data-island=\"runner\""));
    assert!(html.contains("<canvas"));
    for hero in zoomora::content::HEROES {
        assert!(html.contains(hero.name), "{}", hero.name);
    }
    let html = client.get("/en/heroes/").await.text();
    assert!(html.contains("data-island=\"heroes\""));
    let html = client.get("/es/features/").await.text();
    assert!(html.contains("Swift"));
}

#[tokio::test]
async fn unknown_pages_and_redirections() {
    let client = client().await;
    assert_eq!(client.get("/fr/nope/").await.status(), 404);
    assert_eq!(client.get("/de/").await.status(), 404);
    let res = client.get("/fr/heroes").await;
    assert_eq!(res.status(), 301, "trailing slash");
    let res = client
        .get("/")
        .header("accept-language", "es-ES,es;q=0.9")
        .await;
    assert_eq!(res.status(), 302);
    assert_eq!(res.header("location"), Some("/es/"));
}

#[tokio::test]
async fn pwa_sitemap_and_robots() {
    let client = client().await;
    let manifest = client.get("/fr/manifest.webmanifest").await;
    assert_eq!(manifest.status(), 200);
    let manifest = manifest.text();
    assert!(manifest.contains("\"start_url\":\"/fr/\""), "{manifest}");
    assert!(manifest.contains("icon-512.png"));
    assert_eq!(client.get("/sw.js").await.status(), 200);
    let sitemap = client.get("/sitemap.xml").await.text();
    assert_eq!(sitemap.matches("<url>").count(), Route::all().count());
    assert!(sitemap.contains("https://zoomora.test/en/worlds/"));
    assert!(client.get("/robots.txt").await.text().contains("Sitemap:"));
    assert_eq!(client.get("/zoomora.css").await.status(), 200);
    assert_eq!(client.get("/assets/icon-192.png").await.status(), 200);
    let _ = Page::ALL;
}
