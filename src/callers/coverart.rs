pub mod request {
    pub mod create_coverart {
        #[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
        pub struct Request {
            pub song_id: uuid::Uuid,
            pub coverart_queue_id: uuid::Uuid,
        }
    }

    pub mod get_coverart {
        #[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
        pub struct Params {
            pub id: Option<uuid::Uuid>,
            pub song_id: Option<uuid::Uuid>,
        }
    }
}

pub mod response {
    pub mod create_coverart {
        #[derive(Debug, Default, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
        pub struct Response {
            pub message: String,
            pub data: Vec<simodels::coverart::CoverArt>,
        }
    }

    pub mod get_coverart {
        #[derive(Debug, Default, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
        pub struct Response {
            pub message: String,
            pub data: Vec<simodels::coverart::CoverArt>,
        }
    }
}

pub mod endpoint {
    use axum::{Extension, extract, http, response};
    use response::IntoResponse;
    use response::Response as AxumResponse;

    use redis::{
        AsyncTypedCommands, Commands, ConnectionAddr, IntoConnectionInfo, RedisConnectionInfo,
    };

    use super::super::endpoints;
    use crate::repo;
    use crate::repo::queue as repo_queue;

    /// Endpoint to create cover art
    #[utoipa::path(
        post,
        path = endpoints::CREATECOVERART,
        request_body(
            content = super::request::create_coverart::Request,
            description = "Data required to create cover art",
            content_type = "application/json"
            ),
        responses(
            (status = 200, description = "Cover art created", body = super::response::create_coverart::Response),
            (status = 400, description = "Failure in creating cover art", body = super::response::create_coverart::Response)
        )
    )]
    pub async fn create_coverart(
        axum::Extension(pool): axum::Extension<sqlx::PgPool>,
        axum::Json(payload): axum::Json<super::request::create_coverart::Request>,
    ) -> (
        axum::http::StatusCode,
        axum::Json<super::response::create_coverart::Response>,
    ) {
        let mut response = super::response::create_coverart::Response::default();
        let id = payload.coverart_queue_id;

        match repo_queue::data::queue::coverart::get_with_coverart_queue_id(&pool, &id).await {
            Ok((_id, file_key, _bucket, _region, _)) => {
                let lab_config = crate::util::maze::get_config();
                let lr = labyrinth::Labyrinth { config: lab_config };

                match lr.download(&file_key).await {
                    Ok(data) => {
                        let file_type =
                            simeta::detection::coverart::file_type_from_data(&data).unwrap();

                        let coverart_type = if file_type.file_type
                            == simeta::detection::coverart::constants::JPEG_TYPE
                        {
                            simodels::types::CoverArtType::JpegExtension
                        } else if file_type.file_type
                            == simeta::detection::coverart::constants::JPG_TYPE
                        {
                            simodels::types::CoverArtType::JpgExtension
                        } else if file_type.file_type
                            == simeta::detection::coverart::constants::PNG_TYPE
                        {
                            simodels::types::CoverArtType::PngExtension
                        } else {
                            response.message = String::from("Invalid CoverArt type");
                            return (
                                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                                axum::Json(response),
                            );
                        };
                        let filename =
                            simodels::coverart::generate_filename(coverart_type, true).unwrap();

                        let data = labyrinth::Data {
                            raw_data: data,
                            ..Default::default()
                        };
                        let new_file_key = format!("processed/coverart/{filename}");

                        match lr.upload(&new_file_key, &data).await {
                            Ok(_resp) => {
                                // TODO: Change it to the s3 bucket
                                let directory = sienvy::environment::get_root_directory().value;
                                let mut coverart =
                                    simodels::coverart::init::init_coverart_dir_and_filename(
                                        &directory, &filename,
                                    );
                                let song = match crate::repo::song::get_song(
                                    &pool,
                                    &payload.song_id,
                                )
                                .await
                                {
                                    Ok(song) => song,
                                    Err(err) => {
                                        eprintln!("Error: {err:?}");
                                        return (
                                            axum::http::StatusCode::BAD_REQUEST,
                                            axum::Json(response),
                                        );
                                    }
                                };
                                coverart.title = song.album.clone();
                                coverart.file_type = file_type.file_type;
                                coverart.data = data.raw_data;
                                coverart.file_key = new_file_key;

                                match repo::coverart::create(&pool, &coverart, &payload.song_id)
                                    .await
                                {
                                    Ok(id) => {
                                        coverart.song_id = payload.song_id;
                                        coverart.id = id;
                                        println!("Cover Art created");

                                        response.message = String::from("Successful");
                                        response.data.push(coverart);

                                        (axum::http::StatusCode::OK, axum::Json(response))
                                    }
                                    Err(err) => {
                                        response.message = err.to_string();
                                        (axum::http::StatusCode::BAD_REQUEST, axum::Json(response))
                                    }
                                }
                            }
                            Err(err) => {
                                eprintln!("Error: {err:?}");
                                (
                                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                                    axum::Json(response),
                                )
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("Error: {err:?}");
                        (
                            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                            axum::Json(response),
                        )
                    }
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                (
                    axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(response),
                )
            }
        }
    }

    /// Endpoint to get cover art with criteria
    #[utoipa::path(
        get,
        path = super::super::endpoints::GETCOVERART,
        params(
            ("id" = uuid::Uuid, Path, description = "Cover art Id"),
            ("song_id" = uuid::Uuid, Path, description = "Song Id")
            ),
        responses(
            (status = 200, description = "Cover art retrieved", body = super::response::get_coverart::Response),
            (status = 400, description = "Error retrieving cover art", body = super::response::get_coverart::Response)
        )
    )]
    pub async fn get_coverart(
        axum::Extension(pool): axum::Extension<sqlx::PgPool>,
        axum::extract::Query(params): axum::extract::Query<super::request::get_coverart::Params>,
    ) -> (
        axum::http::StatusCode,
        axum::Json<super::response::get_coverart::Response>,
    ) {
        let mut response = super::response::get_coverart::Response::default();

        match params.id {
            Some(id) => match repo::coverart::get_coverart(&pool, &id).await {
                Ok(coverart) => {
                    response.data.push(coverart);
                    response.message = super::super::response::SUCCESSFUL.to_string();
                    (axum::http::StatusCode::OK, axum::Json(response))
                }
                Err(err) => {
                    response.message = err.to_string();
                    (axum::http::StatusCode::BAD_REQUEST, axum::Json(response))
                }
            },
            _ => match params.song_id {
                Some(song_id) => {
                    match repo::coverart::get_coverart_with_song_id(&pool, &song_id).await {
                        Ok(coverart) => {
                            response.data.push(coverart);
                            response.message = super::super::response::SUCCESSFUL.to_string();
                            (axum::http::StatusCode::OK, axum::Json(response))
                        }
                        Err(err) => {
                            response.message = err.to_string();
                            (
                                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                                axum::Json(response),
                            )
                        }
                    }
                }
                None => {
                    response.message = "Invalid parameters".to_string();
                    (axum::http::StatusCode::BAD_REQUEST, axum::Json(response))
                }
            },
        }
    }

    /// Endpoint to download cover art
    #[utoipa::path(
        get,
        path = endpoints::DOWNLOADCOVERART,
        params(
            ("id" = uuid::Uuid, Path, description = "Cover art Id")
            ),
        responses(
            (status = 200, description = "Cover art downloading", body = Vec<u8>),
            (status = 404, description = "Cover art not found", body = Vec<u8>)
        )
    )]
    pub async fn download_coverart(
        Extension(pool): Extension<sqlx::PgPool>,
        extract::Path(id): extract::Path<uuid::Uuid>,
    ) -> (http::StatusCode, AxumResponse) {
        let coverart = match repo::coverart::get_coverart(&pool, &id).await {
            Ok(coverart) => coverart,
            Err(err) => {
                eprintln!("Error: {err:?}");
                return (http::StatusCode::NOT_FOUND, AxumResponse::default());
            }
        };

        let key = format!("coverart-{}", coverart.id);
        let data = match get_from_cache(&key).await {
            Ok(data) => {
                if data.is_empty() {
                    match download_coverart_from_object_storage(&coverart).await {
                        Ok(data) => match add_to_cache(&key, &data).await {
                            Ok(_) => data,
                            Err(err) => {
                                eprintln!("Error: {err:?}");
                                return (
                                    http::StatusCode::INTERNAL_SERVER_ERROR,
                                    AxumResponse::default(),
                                );
                            }
                        },
                        Err(err) => {
                            eprintln!("Error: {err:?}");
                            return (http::StatusCode::NOT_FOUND, AxumResponse::default());
                        }
                    }
                } else {
                    println!("Retrieved from cache");
                    data
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                println!("Fetching from object storage");
                match download_coverart_from_object_storage(&coverart).await {
                    Ok(data) => match add_to_cache(&key, &data).await {
                        Ok(_) => data,
                        Err(err) => {
                            eprintln!("Error: {err:?}");
                            return (
                                http::StatusCode::INTERNAL_SERVER_ERROR,
                                AxumResponse::default(),
                            );
                        }
                    },
                    Err(err) => {
                        eprintln!("Error: {err:?}");
                        return (http::StatusCode::NOT_FOUND, AxumResponse::default());
                    }
                }
            }
        };

        let (file_type, img_type) = match simeta::detection::coverart::file_type_from_data(&data) {
            Ok(file_type) => {
                if file_type.file_type == simeta::detection::coverart::constants::JPEG_TYPE {
                    (file_type, simodels::types::CoverArtType::JpegExtension)
                } else if file_type.file_type == simeta::detection::coverart::constants::JPG_TYPE {
                    (file_type, simodels::types::CoverArtType::JpgExtension)
                } else if file_type.file_type == simeta::detection::coverart::constants::PNG_TYPE {
                    (file_type, simodels::types::CoverArtType::PngExtension)
                } else {
                    return (
                        http::StatusCode::INTERNAL_SERVER_ERROR,
                        AxumResponse::default(),
                    );
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                return (
                    http::StatusCode::INTERNAL_SERVER_ERROR,
                    AxumResponse::default(),
                );
            }
        };
        let bytes = axum::body::Bytes::from(data);
        let mut response = bytes.into_response();
        let headers = response.headers_mut();
        let filename = simodels::coverart::generate_filename(img_type, true).unwrap();
        headers.insert(http::header::CONTENT_TYPE, file_type.mime.parse().unwrap());
        headers.insert(
            http::header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\"")
                .parse()
                .unwrap(),
        );

        (http::StatusCode::OK, response)
    }

    async fn download_coverart_from_object_storage(
        coverart: &simodels::coverart::CoverArt,
    ) -> Result<Vec<u8>, Box<labyrinth::Error>> {
        let lab_config = crate::util::maze::get_config();
        let lr = labyrinth::Labyrinth { config: lab_config };
        match lr.download(&coverart.file_key).await {
            Ok(data) => Ok(data),
            Err(err) => Err(err),
        }
    }

    async fn get_from_cache(cache_key: &str) -> Result<Vec<u8>, redis::RedisError> {
        let info = match rds_conn_info().await {
            Ok(info) => info,
            Err(err) => return Err(err),
        };

        let client = match redis::Client::open(info) {
            Ok(client) => client,
            Err(err) => {
                return Err(err);
            }
        };

        let mut con = match client.get_connection() {
            Ok(con) => con,
            Err(err) => {
                return Err(err);
            }
        };

        let data: Vec<u8> = con.get(cache_key)?;
        Ok(data)
    }

    async fn add_to_cache(cache_key: &str, data: &[u8]) -> Result<(), redis::RedisError> {
        let info = match rds_conn_info().await {
            Ok(info) => info,
            Err(err) => return Err(err),
        };

        let client = match redis::Client::open(info) {
            Ok(client) => client,
            Err(err) => {
                return Err(err);
            }
        };

        let mut con = match client.get_multiplexed_async_connection().await {
            Ok(con) => con,
            Err(err) => {
                return Err(err);
            }
        };

        println!("Adding to the cache");
        con.set(cache_key, data).await?;

        Ok(())
    }

    async fn rds_conn_info() -> Result<redis::ConnectionInfo, redis::RedisError> {
        let env_address = sienvy::environment::get_env("REDIS_HOST");
        let env_port = sienvy::environment::get_env("REDIS_PORT");
        let env_username = sienvy::environment::get_env("REDIS_USERNAME");
        let env_password = sienvy::environment::get_env("REDIS_PASSWORD");
        let address = env_address.value;
        let username = env_username.value;
        let password = env_password.value;
        let port = env_port.value.parse::<u16>().unwrap_or(6379);
        let info = match ConnectionAddr::Tcp(address.to_string(), port).into_connection_info() {
            Ok(info) => &info.set_redis_settings(
                RedisConnectionInfo::default()
                    .set_username(username)
                    .set_password(password)
                    .set_db(0),
            ),
            Err(err) => {
                return Err(err);
            }
        };

        Ok(info.clone())
    }
}
