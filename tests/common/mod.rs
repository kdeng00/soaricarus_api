pub async fn bearer_auth() -> String {
    let token = match test_data::test_token().await {
        Ok(access_token) => access_token,
        Err(err) => {
            assert!(false, "Error: {err:?}");
            String::new()
        }
    };

    format!("Bearer {token}")
}

pub mod db_mgr {
    use std::str::FromStr;

    pub const LIMIT: usize = 6;

    pub async fn get_pool() -> Result<sqlx::PgPool, sqlx::Error> {
        let tm_db_url = sienvy::environment::get_db_url().value;
        let tm_options = sqlx::postgres::PgConnectOptions::from_str(&tm_db_url).unwrap();
        sqlx::PgPool::connect_with(tm_options).await
    }

    pub async fn generate_db_name() -> String {
        let db_name =
            get_database_name().await.unwrap() + &"_" + &uuid::Uuid::new_v4().to_string()[..LIMIT];
        db_name
    }

    pub async fn connect_to_db(db_name: &str) -> Result<sqlx::PgPool, sqlx::Error> {
        let db_url = sienvy::environment::get_db_url().value;
        let options = sqlx::postgres::PgConnectOptions::from_str(&db_url)?.database(db_name);
        sqlx::PgPool::connect_with(options).await
    }

    pub async fn create_database(
        template_pool: &sqlx::PgPool,
        db_name: &str,
    ) -> Result<(), sqlx::Error> {
        let create_query = format!("CREATE DATABASE {}", db_name);
        match sqlx::query(sqlx::AssertSqlSafe(create_query))
            .execute(template_pool)
            .await
        {
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        }
    }

    // Function to drop a database
    pub async fn drop_database(
        template_pool: &sqlx::PgPool,
        db_name: &str,
    ) -> Result<(), sqlx::Error> {
        let drop_query = format!("DROP DATABASE IF EXISTS {} WITH (FORCE)", db_name);
        sqlx::query(sqlx::AssertSqlSafe(drop_query))
            .execute(template_pool)
            .await?;
        Ok(())
    }

    pub async fn get_database_name() -> Result<String, Box<dyn std::error::Error>> {
        let database_url = sienvy::environment::get_db_url().value;
        let parsed_url = url::Url::parse(&database_url)?;

        if parsed_url.scheme() == "postgres" || parsed_url.scheme() == "postgresql" {
            match parsed_url
                .path_segments()
                .and_then(|segments| segments.last().map(|s| s.to_string()))
            {
                Some(sss) => Ok(sss),
                None => Err("Error parsing".into()),
            }
        } else {
            // Handle other database types if needed
            Err("Error parsing".into())
        }
    }

    pub async fn migrations(pool: &sqlx::PgPool) {
        // Run migrations using the sqlx::migrate! macro
        // Assumes your test migrations are in a ./test_migrations folder relative to Cargo.toml
        sqlx::migrate!("./test_migrations")
            .run(pool)
            .await
            .expect("Failed to run migrations");
    }
}

pub mod init {
    use std::time::Duration;

    pub async fn app(pool: sqlx::PgPool) -> axum::Router {
        soaricarus_api::config::init::routes()
            .await
            .layer(axum::Extension(pool))
            .layer(axum::extract::DefaultBodyLimit::max(1024 * 1024 * 1024))
            .layer(tower_http::timeout::TimeoutLayer::with_status_code(
                axum::http::StatusCode::OK,
                Duration::from_secs(300),
            ))
    }
}

pub mod payload_data {
    use serde_json::Value as JsonValue;
    use serde_json::json;

    pub async fn queue_metadata(song_queue_id: &uuid::Uuid) -> JsonValue {
        json!(
        {
                "song_queue_id": song_queue_id,
                "album" : "I",
                "album_artist" : "Kuoth",
                "artist" : "Kuoth",
                "disc" : 1,
                "disc_count" : 1,
                "duration" : 139,
                "genre" : "Alternative Hip-Hop",
                "title" : "Hypocrite Like The Rest",
                "track" : 1,
                "track_count" : 9,
                "year" : 2020
        })
    }

    pub async fn create_song(song_queue_id: &uuid::Uuid, user_id: &uuid::Uuid) -> JsonValue {
        json!({
            "title" : "Hypocrite Like The Rest",
            "artist" : "Kuoth",
            "album_artist": "Kuoth",
            "album": "I",
            "genre" : "Alternative Hip-Hop",
            "date": "2020-01-01",
            "track": 1,
            "disc": 1,
            "track_count": 9,
            "disc_count": 1,
            "duration": 139,
            "audio_type": "flac",
            "user_id": user_id,
            "song_queue_id": song_queue_id
        })
    }

    pub async fn create_playback_queue(
        name: &str,
        device_type: &str,
        user_id: &uuid::Uuid,
    ) -> JsonValue {
        json!({
            "name": name,
            "device_type": device_type,
            "user_id": user_id
        })
    }

    pub async fn clear_playback_queue(playback_queue_id: &uuid::Uuid) -> JsonValue {
        json!({
            "playback_queue_id": playback_queue_id
        })
    }

    pub async fn add_to_playback_queue(
        playback_queue_id: &uuid::Uuid,
        song_id: &uuid::Uuid,
    ) -> JsonValue {
        json!({
            "playback_queue_id": playback_queue_id,
            "song_id": song_id
        })
    }

    pub async fn link_user_to_queued_song(
        song_queue_id: &uuid::Uuid,
        user_id: &uuid::Uuid,
    ) -> JsonValue {
        json!({
            "song_queue_id": song_queue_id,
            "user_id": user_id
        })
    }

    pub async fn link_queued_coverart_to_queued_song(
        song_queue_id: &uuid::Uuid,
        coverart_queue_id: &uuid::Uuid,
    ) -> JsonValue {
        json!({
            "song_queue_id": song_queue_id,
            "coverart_id": coverart_queue_id
        })
    }

    pub async fn create_coverart(
        song_id: &uuid::Uuid,
        coverart_queue_id: &uuid::Uuid,
    ) -> JsonValue {
        json!({
            "song_id": song_id,
            "coverart_queue_id": coverart_queue_id
        })
    }

    pub async fn update_song_queue_status_to_ready(song_queue_id: &uuid::Uuid) -> JsonValue {
        json!({
            "id": song_queue_id,
            "status": soaricarus_api::repo::queue::song::status::READY
        })
    }
}

pub mod request {
    use axum::Router as AxumRouter;
    use axum::http;
    use axum::response::Response as AxumResponse;
    use common_multipart_rfc7578::client::multipart::{
        Body as MultipartBody, Form as MultipartForm,
    };
    use http::Error as AxumHttpError;
    use tower::ServiceExt;

    use super::payload_data;
    use soaricarus_api::callers;

    pub async fn song_queue_req(
        app: &axum::Router,
    ) -> Result<axum::response::Response, axum::http::Error> {
        // Create multipart form
        match run_post(
            Some(ReqBody::Multipart((
                "flac".to_string(),
                "tests/I/track01.flac".to_string(),
            ))),
            soaricarus_api::callers::queue::endpoints::QUEUESONG,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn song_queue_link_req(
        app: &axum::Router,
        song_queue_id: &uuid::Uuid,
        user_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let payload = super::payload_data::link_user_to_queued_song(song_queue_id, user_id).await;

        match run_post(
            Some(ReqBody::Json(payload)),
            soaricarus_api::callers::queue::endpoints::QUEUESONGLINKUSERID,
            axum::http::Method::PATCH,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn fetch_queue_req(
        app: &axum::Router,
    ) -> Result<axum::response::Response, axum::http::Error> {
        match run_post(
            None,
            soaricarus_api::callers::queue::endpoints::NEXTQUEUESONG,
            axum::http::Method::GET,
            false,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn fetch_metadata_queue_req(
        app: &axum::Router,
        id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let uri = format!(
            "{}?id={}",
            soaricarus_api::callers::queue::endpoints::QUEUEMETADATA,
            id
        );

        match run_post(None, &uri, axum::http::Method::GET, false).await {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn fetch_queue_data_req(
        app: &axum::Router,
        id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let raw_uri = String::from(callers::queue::endpoints::QUEUESONGDATA);
        let end_index = raw_uri.len() - 4;
        let mut uri: String = (&raw_uri[..end_index]).to_string();
        uri += &id.to_string();

        match run_post(None, &uri, http::Method::GET, false).await {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn get_playback_queue(
        app: &AxumRouter,
        id: &uuid::Uuid,
    ) -> Result<AxumResponse, AxumHttpError> {
        let uri = format!("{}?id={}", callers::endpoints::GETPLAYBACKQUEUE, id);
        match run_post(None, &uri, http::Method::GET, false).await {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn upload_coverart_queue_req(
        app: &axum::Router,
    ) -> Result<axum::response::Response, axum::http::Error> {
        match run_post(
            Some(ReqBody::Multipart((
                simeta::detection::coverart::constants::JPEG_TYPE.to_string(),
                "tests/I/Coverart-1.jpg".to_string(),
            ))),
            soaricarus_api::callers::queue::endpoints::QUEUECOVERART,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn queue_metadata_req(
        app: &axum::Router,
        song_queue_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let payload = super::payload_data::queue_metadata(&song_queue_id).await;

        match run_post(
            Some(ReqBody::Json(payload)),
            soaricarus_api::callers::queue::endpoints::QUEUEMETADATA,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn coverart_queue_song_queue_link_req(
        app: &axum::Router,
        coverart_id: &uuid::Uuid,
        song_queue_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let payload =
            super::payload_data::link_queued_coverart_to_queued_song(song_queue_id, coverart_id)
                .await;

        match run_post(
            Some(ReqBody::Json(payload)),
            soaricarus_api::callers::queue::endpoints::QUEUECOVERARTLINK,
            axum::http::Method::PATCH,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn create_coverart_req(
        app: &axum::Router,
        song_id: &uuid::Uuid,
        coverart_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let payload = super::payload_data::create_coverart(song_id, coverart_id).await;

        match run_post(
            Some(ReqBody::Json(payload)),
            soaricarus_api::callers::endpoints::CREATECOVERART,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn create_song_req(
        app: &axum::Router,
        song_queue_id: &uuid::Uuid,
        user_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let payload = super::payload_data::create_song(song_queue_id, user_id).await;

        match run_post(
            Some(ReqBody::Json(payload)),
            soaricarus_api::callers::endpoints::CREATESONG,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn update_song_queue_status_req(
        app: &axum::Router,
        song_queue_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let payload = super::payload_data::update_song_queue_status_to_ready(song_queue_id).await;

        match run_post(
            Some(ReqBody::Json(payload)),
            soaricarus_api::callers::queue::endpoints::QUEUESONG,
            axum::http::Method::PATCH,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn get_queued_coverart(
        app: &axum::Router,
        coverart_queue_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let uri = format!(
            "{}?id={}",
            soaricarus_api::callers::queue::endpoints::QUEUECOVERART,
            coverart_queue_id
        );

        match run_post(None, &uri, axum::http::Method::GET, false).await {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn create_playback_queue(
        app: &axum::Router,
        name: &str,
        device_type: &str,
        user_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let uri = soaricarus_api::callers::endpoints::CREATEPLAYBACKQUEUE;
        let payload = super::payload_data::create_playback_queue(name, device_type, user_id).await;
        match run_post(
            Some(ReqBody::Json(payload)),
            uri,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn add_to_playback_queue(
        app: &AxumRouter,
        playback_queue_id: &uuid::Uuid,
        song_id: &uuid::Uuid,
    ) -> Result<AxumResponse, AxumHttpError> {
        let uri = soaricarus_api::callers::endpoints::ADDPLAYBACKQUEUE;
        let payload = payload_data::add_to_playback_queue(playback_queue_id, song_id).await;

        match run_post(
            Some(ReqBody::Json(payload)),
            uri,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(AxumHttpError::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn get_playback_queue_item(
        app: &AxumRouter,
        playback_queue_id: &uuid::Uuid,
    ) -> Result<AxumResponse, AxumHttpError> {
        let uri = format!(
            "{}?playback_queue_id={}",
            callers::endpoints::GETPLAYBACKQUEUEITEM,
            playback_queue_id
        );
        match run_post(None, &uri, http::Method::GET, false).await {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub async fn clear_playback_queue(
        app: &axum::Router,
        playback_queue_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        let uri = soaricarus_api::callers::endpoints::CLEARPLAYBACKQUEUE;
        let payload = super::payload_data::clear_playback_queue(playback_queue_id).await;
        match run_post(
            Some(ReqBody::Json(payload)),
            uri,
            axum::http::Method::POST,
            true,
        )
        .await
        {
            Ok(request) => match app.clone().oneshot(request).await {
                Ok(response) => Ok(response),
                // Err(err) => Err(axum::http::Error::from(err)),
            },
            Err(err) => Err(err),
        }
    }

    pub enum ReqBody {
        Json(serde_json::Value),
        Multipart((String, String)),
    }

    pub async fn run_post(
        payload: Option<ReqBody>,
        uri: &str,
        method: axum::http::Method,
        has_body: bool,
    ) -> Result<axum::http::Request<axum::body::Body>, axum::http::Error> {
        let mut content_type = "application/json; charset=utf-8".to_string();
        let body = if has_body {
            assert_eq!(
                true,
                payload.is_some(),
                "Has request body and payload has data"
            );

            match payload {
                Some(p) => match p {
                    ReqBody::Json(val) => axum::body::Body::from(val.to_string()),
                    ReqBody::Multipart((t, p)) => {
                        let mut form = MultipartForm::default();
                        let _ = form.add_file(t, p);

                        content_type = form.content_type();
                        let body = MultipartBody::from(form);
                        axum::body::Body::from_stream(body)
                    }
                },
                None => {
                    eprintln!("This should not empty");
                    axum::body::Body::empty()
                }
            }
        } else {
            axum::body::Body::empty()
        };
        match axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header(axum::http::header::CONTENT_TYPE, content_type)
            .header(
                axum::http::header::AUTHORIZATION,
                super::bearer_auth().await,
            )
            .body(body)
        {
            Ok(t) => Ok(t),
            Err(err) => Err(err),
        }
    }
}

pub mod sequence_flow {
    pub const TEST_SONG_01_FILE_KEY: &str = "processed/song/track01.flac";
    pub const TEST_SONG_02_FILE_KEY: &str = "processed/song/track02.flac";

    pub const TEST_COVERART_01_FILE_KEY: &str = "processed/coverart/Coverart-1.jpg";
    pub const TEST_COVERART_02_FILE_KEY: &str = "processed/coverart/Coverart-2.jpg";

    pub struct SongBucket {
        pub file_key: String,
        pub path: String,
    }

    pub struct CoverArtBucket {
        pub file_key: String,
        pub path: String,
    }

    pub async fn upload_test_songs_to_bucket() {
        let songs = vec![
            SongBucket {
                file_key: TEST_SONG_01_FILE_KEY.to_string(),
                path: "tests/I/track01.flac".to_string(),
            },
            SongBucket {
                file_key: TEST_SONG_02_FILE_KEY.to_string(),
                path: "tests/I/track02.flac".to_string(),
            },
        ];

        let lab_config = soaricarus_api::util::maze::get_config();
        let lr = labyrinth::Labyrinth { config: lab_config };

        for song in &songs {
            let p = std::path::Path::new(&song.path);
            match tokio::fs::File::open(p).await {
                Ok(mut _file) => {
                    let data = labyrinth::Data {
                        filepath: song.path.clone(),
                        ..Default::default()
                    };

                    match lr.upload(&song.file_key, &data).await {
                        Ok(_) => {}
                        Err(err) => {
                            assert!(false, "Error: {err:?}");
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {err:?}");
                }
            };
        }
    }

    pub async fn upload_test_coverarts_to_bucket() {
        let coverarts = vec![
            CoverArtBucket {
                file_key: TEST_COVERART_01_FILE_KEY.to_string(),
                path: "tests/I/Coverart-1.jpg".to_string(),
            },
            CoverArtBucket {
                file_key: TEST_COVERART_02_FILE_KEY.to_string(),
                path: "tests/I/Coverart-2.jpg".to_string(),
            },
        ];

        let lab_config = soaricarus_api::util::maze::get_config();
        let lr = labyrinth::Labyrinth { config: lab_config };

        for coverart in &coverarts {
            let p = std::path::Path::new(&coverart.path);
            match tokio::fs::File::open(p).await {
                Ok(mut _file) => {
                    let data = labyrinth::Data {
                        filepath: coverart.path.clone(),
                        ..Default::default()
                    };

                    match lr.upload(&coverart.file_key, &data).await {
                        Ok(_) => {}
                        Err(err) => {
                            assert!(false, "Error: {err:?}");
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {err:?}");
                }
            };
        }
    }

    pub async fn delete_test_songs_from_bucket() {
        let songs = vec![
            SongBucket {
                file_key: TEST_SONG_01_FILE_KEY.to_string(),
                path: "tests/I/track01.flac".to_string(),
            },
            SongBucket {
                file_key: TEST_SONG_02_FILE_KEY.to_string(),
                path: "tests/I/track02.flac".to_string(),
            },
        ];

        let lab_config = soaricarus_api::util::maze::get_config();
        let lr = labyrinth::Labyrinth { config: lab_config };

        for song in &songs {
            match lr.delete(&song.file_key).await {
                Ok(_) => {}
                Err(err) => {
                    assert!(false, "Error: {err:?}");
                }
            }
        }
    }

    // Flow for queueing song
    pub async fn queue_song_flow(
        app: &axum::Router,
    ) -> Result<(axum::response::Response, uuid::Uuid), axum::http::Error> {
        upload_test_songs_to_bucket().await;
        match super::request::song_queue_req(&app).await {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::queue::song::response::song_queue::Response,
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                assert_eq!(false, resp.data[0].is_nil(), "Should not be empty");
                let song_queue_id = resp.data[0];
                assert_eq!(false, song_queue_id.is_nil(), "Should not be empty");

                let user_id = super::test_data::TEST_USER_ID;

                match super::request::song_queue_link_req(&app, &song_queue_id, &user_id).await {
                    Ok(response) => {
                        let resp = super::util::get_resp_data::<
                            soaricarus_api::callers::queue::song::response::link_user_id::Response,
                        >(response)
                        .await;
                        assert_eq!(
                            false,
                            resp.data.is_empty(),
                            "The response should not be empty"
                        );

                        match super::request::queue_metadata_req(&app, &song_queue_id).await {
                            Ok(response) => {
                                let resp = super::util::get_resp_data::<
                                        soaricarus_api::callers::queue::song::response::song_queue::Response,
                                    >(response)
                                    .await;
                                assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                                let id = resp.data[0];

                                match super::request::fetch_metadata_queue_req(&app, &id).await {
                                    Ok(response) => Ok((response, user_id)),
                                    Err(err) => Err(err),
                                }
                            }
                            Err(err) => Err(err),
                        }
                    }
                    Err(err) => Err(err),
                }
            }
            Err(err) => Err(err),
        }
    }

    // Flow for queueing coverart
    pub async fn queue_coverart_flow(
        app: &axum::Router,
        song_queue_id: &uuid::Uuid,
    ) -> Result<axum::response::Response, axum::http::Error> {
        upload_test_coverarts_to_bucket().await;
        match super::request::upload_coverart_queue_req(&app).await {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::queue::coverart::response::queue::Response,
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                let coverart_id = resp.data[0];
                assert_eq!(false, coverart_id.is_nil(), "Should not be empty");

                match super::request::coverart_queue_song_queue_link_req(
                    &app,
                    &coverart_id,
                    &song_queue_id,
                )
                .await
                {
                    Ok(response) => {
                        let resp = super::util::get_resp_data::<
                            soaricarus_api::callers::queue::coverart::response::link::Response,
                        >(response)
                        .await;
                        assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                        let resp_coverart_id = resp.data[0].coverart_id;
                        let resp_song_queue_id = resp.data[0].song_queue_id;

                        assert_eq!(false, resp_coverart_id.is_nil(), "Should not be empty");
                        assert_eq!(false, resp_song_queue_id.is_nil(), "Should not be empty");

                        match super::request::get_queued_coverart(&app, &resp_coverart_id).await {
                            Ok(response) => Ok(response),
                            Err(err) => Err(err),
                        }
                    }
                    Err(err) => Err(err),
                }
            }
            Err(err) => Err(err),
        }
    }

    // Returns coverart response and song_queue_id
    pub async fn queue_song_and_coverart_flow(
        app: &axum::Router,
    ) -> Result<(axum::response::Response, uuid::Uuid), axum::http::Error> {
        match queue_song_flow(&app).await {
            Ok((song_response, user_id)) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::queue::metadata::response::fetch_metadata::Response,
                >(song_response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Data should not be empty");
                let song_queue_id = resp.data[0].song_queue_id;

                match super::request::create_song_req(&app, &song_queue_id, &user_id).await {
                    Ok(response) => {
                        let resp = super::util::get_resp_data::<
                            soaricarus_api::callers::song::response::create_metadata::Response,
                        >(response)
                        .await;
                        assert_eq!(
                            false,
                            resp.data.is_empty(),
                            "No songs found, Response {:?}",
                            resp
                        );
                        let song = &resp.data[0];
                        let song_id = song.id;
                        assert_eq!(
                            false,
                            song_id.is_nil(),
                            "Song id should not be nil {:?}",
                            song
                        );

                        match queue_coverart_flow(&app, &song_queue_id).await {
                            Ok(response) => Ok((response, song_queue_id)),
                            Err(err) => {
                                assert!(false, "Error: {:?}", err);
                                Err(err)
                            }
                        }
                    }
                    Err(err) => {
                        assert!(false, "Error: {:?}", err);
                        Err(err)
                    }
                }
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
                Err(err)
            }
        }
    }

    // TODO: Add playback queue flow
}

pub mod test_data {
    pub const TEST_USER_ID: uuid::Uuid = uuid::uuid!("cc938368-615a-4694-b2ca-6e122fa31c52");
    pub const TEST_SONG_ID: uuid::Uuid = uuid::uuid!("44cf7940-34ff-489f-9124-d0ec90a55af9");

    pub const DEVICE_TYPE: &str = "BROWSER";
    pub const NAME: &str = "DougDimmaDome Browser Queue";

    pub async fn test_token() -> Result<String, josekit::JoseError> {
        let key: String = sienvy::environment::get_secret_main_key().value;
        let (message, issuer, audience) = token_fields();

        let token_resource = simodels::token::TokenResource {
            message: message,
            issuer: issuer,
            audiences: vec![audience],
            id: TEST_USER_ID,
        };

        match simodels::token::create_token(&key, &token_resource, time::Duration::hours(1)) {
            Ok((access_token, _some_time)) => Ok(access_token),
            Err(err) => Err(err),
        }
    }

    pub fn token_fields() -> (String, String, String) {
        (
            "What a twist!".to_string(),
            "soaricarus_test".to_string(),
            "soaricarus".to_string(),
        )
    }
}

pub mod util {
    use axum::response;

    pub async fn resp_to_bytes(
        response: response::Response,
    ) -> Result<axum::body::Bytes, axum::Error> {
        axum::body::to_bytes(response.into_body(), usize::MAX).await
    }

    pub async fn get_resp_data<Data>(response: response::Response) -> Data
    where
        Data: for<'a> serde::Deserialize<'a>,
    {
        let body = resp_to_bytes(response).await.unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    pub async fn format_url_with_value(endpoint: &str, value: &uuid::Uuid) -> String {
        let last = endpoint.len() - 5;
        format!("{}/{value}", &endpoint[0..last])
    }
}
