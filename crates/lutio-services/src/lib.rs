pub mod http;
pub mod registry;
pub mod soundcloud;
pub mod spotify;
pub mod youtube;

pub use registry::ProviderRegistry;
pub use soundcloud::SoundCloudProvider;
pub use spotify::SpotifyProvider;
pub use youtube::YouTubeProvider;

#[cfg(test)]
mod tests {
    use super::*;
    use lutio_core::{LutioError, MediaProvider, ProviderId, SearchQuery};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_http(status: &str, body: String) -> std::io::Result<String> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let status_owned = status.to_string();
        tokio::spawn(async move {
            if let Ok((mut stream, _)) = listener.accept().await {
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf).await;
                let resp = format!(
                    "HTTP/1.1 {status_owned}\r\n\
                     Content-Type: application/json\r\n\
                     Content-Length: {}\r\n\
                     Connection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
            }
        });
        Ok(format!("http://{addr}"))
    }

    #[tokio::test]
    async fn youtube_search_oembed_and_auth_expired() -> Result<(), Box<dyn std::error::Error>> {
        let body = serde_json::json!({
            "nextPageToken": "PAGE2",
            "pageInfo": { "totalResults": 1 },
            "items": [{
                "id": { "videoId": "vid123" },
                "snippet": {
                    "title": "Rust Official Talk",
                    "channelTitle": "Rust Foundation",
                    "channelId": "UC123",
                    "thumbnails": {
                        "high": { "url": "https://i.ytimg.com/vi/vid123/hqdefault.jpg" }
                    }
                }
            }]
        })
        .to_string();
        let base = spawn_mock_http("200 OK", body).await?;
        let yt = YouTubeProvider::new_for_testing(
            Some("test-key".into()),
            base.clone(),
            format!("{base}/oembed"),
        )?;

        let page = yt
            .search(&SearchQuery {
                query: "rust".into(),
                providers: vec![ProviderId::YouTube],
                limit_per_provider: 5,
                page_token: None,
            })
            .await?;
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.next_page_token.as_deref(), Some("PAGE2"));

        let unauth = spawn_mock_http("401 Unauthorized", "{}".into()).await?;
        let yt_bad =
            YouTubeProvider::new_for_testing(Some("expired".into()), unauth.clone(), unauth)?;
        let res = yt_bad
            .search(&SearchQuery {
                query: "rust".into(),
                providers: vec![ProviderId::YouTube],
                limit_per_provider: 5,
                page_token: None,
            })
            .await;
        assert!(matches!(res, Err(LutioError::AuthExpired(_))));
        Ok(())
    }

    #[tokio::test]
    async fn spotify_and_soundcloud_unconfigured_return_honest_errors(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let sp = SpotifyProvider::new(None)?;
        let res = sp
            .search(&SearchQuery {
                query: "jazz".into(),
                providers: vec![ProviderId::Spotify],
                limit_per_provider: 5,
                page_token: None,
            })
            .await;
        assert!(matches!(res, Err(LutioError::NotConfigured(_))));

        let sc = SoundCloudProvider::new(None)?;
        let res2 = sc
            .search(&SearchQuery {
                query: "synth".into(),
                providers: vec![ProviderId::SoundCloud],
                limit_per_provider: 5,
                page_token: None,
            })
            .await;
        assert!(matches!(res2, Err(LutioError::NotConfigured(_))));
        Ok(())
    }
}
