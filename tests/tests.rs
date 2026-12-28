mod common;

use std::io::Write;

use tower::ServiceExt;

use common::{db_mgr, init, request, sequence_flow, test_data, util};
use soaricarus_api::{callers, db};

#[tokio::test]
async fn test_song_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::song::response::song_queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            assert_eq!(false, resp.data[0].is_nil(), "Should not be empty");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
    sequence_flow::delete_test_songs_from_bucket().await;
}

#[tokio::test]
async fn test_song_queue_link_user_id() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::song::response::song_queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            assert_eq!(false, resp.data[0].is_nil(), "Should not be empty");

            let song_queue_id = &resp.data[0];
            let user_id = test_data::TEST_USER_ID;
            println!("User Id: {user_id:?}");

            match request::song_queue_link_req(&app, &song_queue_id, &user_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::song::response::link_user_id::Response,
                    >(response)
                    .await;
                    let collected_user_id = &resp.data[0];

                    assert!(
                        !collected_user_id.is_nil(),
                        "Collected user id should not be nil {collected_user_id:?}"
                    );
                    assert_eq!(
                        user_id, *collected_user_id,
                        "User Id is different. First {user_id:?} Second {collected_user_id:?}"
                    );
                }
                Err(err) => {
                    assert!(
                        false,
                        "Error: {err:?} songQueue Id {song_queue_id:?} user id {user_id:?}"
                    );
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_song_fetch_queue_item() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match sequence_flow::queue_song_and_coverart_flow(&app).await {
        Ok((resp_one, song_queue_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::coverart::response::fetch_coverart_no_data::Response,
            >(resp_one)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");

            let _resp_coverart_queue_id = resp.data[0].id;

            let old = soaricarus_api::repo::queue::song::status::PENDING;
            let target_status = soaricarus_api::repo::queue::song::status::READY;

            match request::update_song_queue_status_req(&app, &song_queue_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::song::response::update_status::Response,
                    >(response)
                    .await;
                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                    let changed_status = &resp.data[0];

                    assert_eq!(*old, changed_status.old_status, "Old status does not match");
                    assert_eq!(
                        target_status, changed_status.new_status,
                        "New status does not match"
                    );

                    match request::fetch_queue_req(&app).await {
                        Ok(response) => {
                            let resp = util::get_resp_data::<
                                soaricarus_api::callers::queue::song::response::fetch_queue_song::Response,
                            >(response)
                            .await;
                            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                        }
                        Err(err) => {
                            assert!(false, "Error: {:?}", err);
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_update_song_from_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::song::response::song_queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            assert_eq!(false, resp.data[0].is_nil(), "Should not be empty");

            let id = &resp.data[0];

            match request::fetch_queue_data_req(&app, &id).await {
                Ok(response) => match util::resp_to_bytes(response).await {
                    Ok(bytes) => {
                        assert_eq!(false, bytes.is_empty(), "Queued data should not be empty");

                        let temp_file =
                            tempfile::tempdir().expect("Could not create test directory");
                        let test_dir = String::from(temp_file.path().to_str().unwrap());
                        let song = simodels::song::Song {
                            directory: test_dir,
                            filename: simodels::song::generate_filename(
                                simodels::types::MusicType::FlacExtension,
                                true,
                            )
                            .unwrap(),
                            data: bytes.to_vec(),
                            ..Default::default()
                        };
                        match song.save_to_filesystem() {
                            Ok(_) => {}
                            Err(err) => {
                                assert!(false, "Error: {err:?}")
                            }
                        }
                        let songpath = song.song_path().unwrap();

                        let raw_uri = String::from(
                            soaricarus_api::callers::queue::endpoints::QUEUESONGUPDATE,
                        );
                        let end_index = raw_uri.len() - 5;

                        let uri =
                            format!("{}/{}", (&raw_uri[..end_index]).to_string(), id.to_string());

                        match app
                            .clone()
                            .oneshot(
                                request::run_post(
                                    Some(request::ReqBody::Multipart((
                                        "flac".to_string(),
                                        songpath,
                                    ))),
                                    &uri,
                                    axum::http::Method::PATCH,
                                    true,
                                )
                                .await
                                .unwrap(),
                            )
                            .await
                        {
                            Ok(response) => {
                                let resp = util::get_resp_data::<
                                    soaricarus_api::callers::queue::song::response::update_song_queue::Response,
                                >(response)
                                .await;
                                assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                                let updated_song_queued_id = resp.data[0];
                                assert_eq!(
                                    updated_song_queued_id, *id,
                                    "Song queue Id should match, but they don't. {:?} {:?}",
                                    updated_song_queued_id, id
                                );
                            }
                            Err(err) => {
                                assert!(false, "Error: {:?}", err);
                            }
                        }
                    }
                    Err(err) => {
                        assert!(false, "Error: {:?}", err);
                    }
                },
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_song_fetch_queue_data() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::song::response::song_queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            assert_eq!(false, resp.data[0].is_nil(), "Should not be empty");
            let id = resp.data[0];

            match request::fetch_queue_data_req(&app, &id).await {
                Ok(response) => match util::resp_to_bytes(response).await {
                    Ok(bytes) => {
                        assert_eq!(false, bytes.is_empty(), "Queued data should not be empty");
                    }
                    Err(err) => {
                        assert!(false, "Error: {:?}", err);
                    }
                },
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_song_queue_update_status() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match sequence_flow::queue_song_and_coverart_flow(&app).await {
        Ok((resp_one, song_queue_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::coverart::response::fetch_coverart_no_data::Response,
            >(resp_one)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");

            let _resp_coverart_queue_id = resp.data[0].id;

            let old = soaricarus_api::repo::queue::song::status::PENDING;
            let done = soaricarus_api::repo::queue::song::status::READY;

            match request::update_song_queue_status_req(&app, &song_queue_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::song::response::update_status::Response,
                    >(response)
                    .await;
                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                    let changed_status = &resp.data[0];

                    assert_eq!(*old, changed_status.old_status, "Old status does not match");
                    assert_eq!(done, changed_status.new_status, "New status does not match");
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_song_metadata_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::song::response::song_queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            assert_eq!(false, resp.data[0].is_nil(), "Should not be empty");

            match request::queue_metadata_req(&app, &resp.data[0]).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::song::response::song_queue::Response,
                    >(response)
                    .await;
                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_get_metadata_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match sequence_flow::queue_song_flow(&app).await {
        Ok((response, _user_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::metadata::response::fetch_metadata::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Data should not be empty");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_song_coverart_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match request::upload_coverart_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::coverart::response::queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            let id = resp.data[0];
            assert_eq!(false, id.is_nil(), "Should not be empty");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_song_coverart_queue_link() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::coverart::response::queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            let song_queue_id = resp.data[0];
            assert_eq!(false, song_queue_id.is_nil(), "Should not be empty");

            // Send request
            match request::upload_coverart_queue_req(&app).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::coverart::response::queue::Response,
                    >(response)
                    .await;
                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                    let coverart_id = resp.data[0];
                    assert_eq!(false, coverart_id.is_nil(), "Should not be empty");

                    match request::coverart_queue_song_queue_link_req(
                        &app,
                        &coverart_id,
                        &song_queue_id,
                    )
                    .await
                    {
                        Ok(response) => {
                            let resp = util::get_resp_data::<
                                soaricarus_api::callers::queue::coverart::response::link::Response,
                            >(response)
                            .await;
                            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                            let resp_coverart_id = resp.data[0].coverart_id;
                            let resp_song_queue_id = resp.data[0].song_queue_id;

                            assert_eq!(false, resp_coverart_id.is_nil(), "Should not be empty");
                            assert_eq!(false, resp_song_queue_id.is_nil(), "Should not be empty");
                        }
                        Err(err) => {
                            assert!(false, "Error: {:?}", err);
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_fetch_coverart_queue_without_data() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::coverart::response::queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            let song_queue_id = resp.data[0];
            assert_eq!(false, song_queue_id.is_nil(), "Should not be empty");

            match sequence_flow::queue_coverart_flow(&app, &song_queue_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::coverart::response::fetch_coverart_no_data::Response,
                    >(response)
                    .await;
                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_fetch_coverart_queue_with_data() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match request::song_queue_req(&app).await {
        Ok(response) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::coverart::response::queue::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            let song_queue_id = resp.data[0];
            assert_eq!(false, song_queue_id.is_nil(), "Should not be empty");

            // Send request
            match request::upload_coverart_queue_req(&app).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
                        soaricarus_api::callers::queue::coverart::response::queue::Response,
                    >(response)
                    .await;
                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                    let coverart_id = resp.data[0];
                    assert_eq!(false, coverart_id.is_nil(), "Should not be empty");

                    match request::coverart_queue_song_queue_link_req(
                        &app,
                        &coverart_id,
                        &song_queue_id,
                    )
                    .await
                    {
                        Ok(response) => {
                            let resp = util::get_resp_data::<
                                soaricarus_api::callers::queue::coverart::response::link::Response,
                            >(response)
                            .await;
                            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                            let resp_coverart_id = resp.data[0].coverart_id;
                            let resp_song_queue_id = resp.data[0].song_queue_id;

                            assert_eq!(false, resp_coverart_id.is_nil(), "Should not be empty");
                            assert_eq!(false, resp_song_queue_id.is_nil(), "Should not be empty");

                            let raw_uri = String::from(
                                soaricarus_api::callers::queue::endpoints::QUEUECOVERARTDATA,
                            );
                            let end_index = raw_uri.len() - 5;
                            let uri = format!(
                                "{}/{}",
                                (&raw_uri[..end_index]).to_string(),
                                resp_coverart_id
                            );
                            println!("Uri: {:?}", uri);

                            match app
                                .clone()
                                .oneshot(
                                    request::run_post(None, &uri, axum::http::Method::GET, false)
                                        .await
                                        .unwrap(),
                                )
                                .await
                            {
                                Ok(response) => match util::resp_to_bytes(response).await {
                                    Ok(bytes) => {
                                        assert_eq!(
                                            false,
                                            bytes.is_empty(),
                                            "Downloaded coverart data should not be empty"
                                        );
                                        let temp_file = tempfile::tempdir()
                                            .expect("Could not create test directory");
                                        let test_dir =
                                            String::from(temp_file.path().to_str().unwrap());
                                        let new_file = format!("{}/new_image.jpeg", test_dir);

                                        let mut file = std::fs::File::create(&new_file).unwrap();
                                        file.write_all(&bytes).unwrap();
                                    }
                                    Err(err) => {
                                        assert!(false, "Error: {:?}", err);
                                    }
                                },
                                Err(err) => {
                                    assert!(false, "Error: {:?}", err);
                                }
                            }
                        }
                        Err(err) => {
                            assert!(false, "Error: {:?}", err);
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_create_song() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match sequence_flow::queue_song_flow(&app).await {
        Ok((response, user_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::metadata::response::fetch_metadata::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Data should not be empty");
            let song_q_id = resp.data[0].song_queue_id;

            match request::create_song_req(&app, &song_q_id, &user_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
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
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_create_coverart() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match sequence_flow::queue_song_flow(&app).await {
        Ok((response, user_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::metadata::response::fetch_metadata::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Data should not be empty");
            let song_queue_id = resp.data[0].song_queue_id;

            match request::create_song_req(&app, &song_queue_id, &user_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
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

                    match sequence_flow::queue_coverart_flow(&app, &song_queue_id).await {
                        Ok(response) => {
                            let resp = util::get_resp_data::<
                                                soaricarus_api::callers::queue::coverart::response::fetch_coverart_no_data::Response,
                                            >(response)
                                            .await;
                            assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                            let resp_queue_coverart_id = resp.data[0].id;

                            match request::create_coverart_req(
                                &app,
                                &song_id,
                                &resp_queue_coverart_id,
                            )
                            .await
                            {
                                Ok(response) => {
                                    let resp = util::get_resp_data::<
                                                        soaricarus_api::callers::coverart::response::create_coverart::Response,
                                                    >(response)
                                                    .await;
                                    assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                                }
                                Err(err) => {
                                    assert!(false, "Error: {:?}", err);
                                }
                            }
                        }
                        Err(err) => {
                            assert!(false, "Error: {:?}", err);
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_wipe_data_from_song_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    // Send request
    match sequence_flow::queue_song_flow(&app).await {
        Ok((response, user_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::metadata::response::fetch_metadata::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Data should not be empty");
            let song_q_id = resp.data[0].song_queue_id;

            match request::create_song_req(&app, &song_q_id, &user_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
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

                    let payload = serde_json::json!({
                        "song_queue_id": song_q_id
                    });

                    match app
                        .clone()
                        .oneshot(
                            request::run_post(
                                Some(request::ReqBody::Json(payload)),
                                soaricarus_api::callers::queue::endpoints::QUEUESONGDATAWIPE,
                                axum::http::Method::PATCH,
                                true,
                            )
                            .await
                            .unwrap(),
                        )
                        .await
                    {
                        Ok(response) => {
                            let resp = util::get_resp_data::<soaricarus_api::callers::queue::song::response::wipe_data_from_song_queue::Response>(response).await;
                            assert_eq!(
                                false,
                                resp.data.is_empty(),
                                "Failure in wiping data from song queue {:?}",
                                resp
                            );

                            let returned_id = &resp.data[0];
                            assert_eq!(
                                false,
                                returned_id.is_nil(),
                                "Returned id should not be nil {:?}",
                                returned_id
                            );
                            assert_eq!(
                                *returned_id, song_q_id,
                                "Returned id does not match sent id {:?} {:?}",
                                returned_id, song_q_id
                            );
                        }
                        Err(err) => {
                            assert!(false, "Error: {:?}", err);
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

#[tokio::test]
async fn test_wipe_data_from_coverart_queue() {
    let tm_pool = db_mgr::get_pool().await.unwrap();
    let db_name = db_mgr::generate_db_name().await;

    match db_mgr::create_database(&tm_pool, &db_name).await {
        Ok(_) => {
            println!("Success");
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    }

    let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
    db::migrations(&pool).await;

    let app = init::app(pool).await;

    match sequence_flow::queue_song_flow(&app).await {
        Ok((response, user_id)) => {
            let resp = util::get_resp_data::<
                soaricarus_api::callers::queue::metadata::response::fetch_metadata::Response,
            >(response)
            .await;
            assert_eq!(false, resp.data.is_empty(), "Data should not be empty");
            let song_queue_id = resp.data[0].song_queue_id;

            match request::create_song_req(&app, &song_queue_id, &user_id).await {
                Ok(response) => {
                    let resp = util::get_resp_data::<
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

                    eprintln!("Song: {:?}", song);

                    match sequence_flow::queue_coverart_flow(&app, &song_queue_id).await {
                        Ok(response) => {
                            let resp = util::get_resp_data::<
                                soaricarus_api::callers::queue::coverart::response::fetch_coverart_no_data::Response,
                            >(response)
                            .await;
                            assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                            let resp_coverart_queue_id = resp.data[0].id;

                            let payload = serde_json::json!({
                                "coverart_queue_id": resp_coverart_queue_id
                            });

                            match app
                                .clone()
                                .oneshot(
                                    request::run_post(
                                        Some(request::ReqBody::Json(payload)),
                                        soaricarus_api::callers::queue::endpoints::QUEUECOVERARTDATAWIPE,
                                        axum::http::Method::PATCH,
                                        true,
                                    )
                                    .await
                                    .unwrap(),
                                )
                                .await
                            {
                                Ok(response) => {
                                    let resp = util::get_resp_data::<
                                        soaricarus_api::callers::queue::coverart::response::wipe_data_from_coverart_queue::Response,
                                    >(response)
                                    .await;
                                    assert_eq!(
                                        false,
                                        resp.data.is_empty(),
                                        "Should not be empty"
                                    );
                                }
                                Err(err) => {
                                    assert!(false, "Error: {:?}", err);
                                }
                            }
                        }
                        Err(err) => {
                            assert!(false, "Error: {:?}", err);
                        }
                    }
                }
                Err(err) => {
                    assert!(false, "Error: {:?}", err);
                }
            }
        }
        Err(err) => {
            assert!(false, "Error: {:?}", err);
        }
    };

    let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
}

// NOTE: This was probably done so the tests in this module run after
// all the other tests finished
pub mod zzz_after_song_queue {
    use futures::StreamExt;
    use tower::ServiceExt;

    use super::callers;
    use super::test_data as outer_test_data;
    use super::{db_mgr, init, request, util};

    #[tokio::test]
    async fn test_get_songs() {
        let tm_pool = db_mgr::get_pool().await.unwrap();
        let db_name = db_mgr::generate_db_name().await;

        match db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = init::app(pool).await;

        let (id, _, _, _) = test_data::song_id().await.unwrap();

        let uri = format!("{}?id={id}", callers::endpoints::GETSONGS);

        match app
            .clone()
            .oneshot(
                request::run_post(None, &uri, axum::http::Method::GET, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let resp =
                    super::util::get_resp_data::<callers::song::response::get_songs::Response>(
                        response,
                    )
                    .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                let song = resp.data[0].clone();
                assert_eq!(id, song.id, "Id does not match {song:?}");
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_get_coverart() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        let id = test_data::coverart_id().await.unwrap();

        let uri = format!(
            "{}?id={id}",
            soaricarus_api::callers::endpoints::GETCOVERART
        );

        match app
            .clone()
            .oneshot(
                super::request::run_post(None, &uri, axum::http::Method::GET, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::coverart::response::get_coverart::Response,
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                let coverart = resp.data[0].clone();
                assert_eq!(id, coverart.id, "Id does not match {coverart:?}");
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_get_coverart_with_song_id() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        let (song_id, _, _, _) = test_data::song_id().await.unwrap();

        let uri = format!(
            "{}?song_id={song_id}",
            soaricarus_api::callers::endpoints::GETCOVERART
        );

        match app
            .clone()
            .oneshot(
                super::request::run_post(None, &uri, axum::http::Method::GET, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::coverart::response::get_coverart::Response,
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                let coverart = resp.data[0].clone();
                assert_eq!(
                    song_id, coverart.song_id,
                    "Song Id does not match {coverart:?}"
                );
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    pub mod test_data {
        pub async fn song_id() -> Result<(uuid::Uuid, String, String, String), uuid::Error> {
            match uuid::Uuid::parse_str("44cf7940-34ff-489f-9124-d0ec90a55af9") {
                Ok(id) => Ok((
                    id,
                    String::from("tests/I/"),
                    String::from("track01.flac"),
                    String::from("tests/I/Coverart-1.jpg"),
                )),
                Err(err) => Err(err),
            }
        }

        pub async fn other_song_id()
        -> Result<(uuid::Uuid, (String, String), (String, String)), uuid::Error> {
            match uuid::Uuid::parse_str("94cf7940-34ff-489f-9124-d0ec90a55af4") {
                Ok(id) => Ok((
                    id,
                    (String::from("tests/I/"), String::from("track02.flac")),
                    (String::from("tests/I/"), String::from("Coverart-2.jpg")),
                )),
                Err(err) => Err(err),
            }
        }

        pub async fn coverart_id() -> Result<uuid::Uuid, uuid::Error> {
            uuid::Uuid::parse_str("996122cd-5ae9-4013-9934-60768d3006ed")
        }
    }

    #[tokio::test]
    async fn test_stream_song() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        let (id, _, _, _) = test_data::song_id().await.unwrap();

        let my_url = soaricarus_api::callers::endpoints::STREAMSONG;
        let last = my_url.len() - 5;
        let uri = format!("{}/{id}", &my_url[0..last]);

        match app
            .clone()
            .oneshot(
                super::request::run_post(None, &uri, axum::http::Method::GET, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let e = response.into_body();
                let mut data = e.into_data_stream();
                while let Some(chunk) = data.next().await {
                    match chunk {
                        Ok(_data) => {}
                        Err(err) => {
                            assert!(false, "Error: {err:?}");
                        }
                    }
                }
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_download_song() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        let (id, _, _, _) = test_data::song_id().await.unwrap();

        let uri = super::util::format_url_with_value(
            soaricarus_api::callers::endpoints::DOWNLOADSONG,
            &id,
        )
        .await;

        match app
            .clone()
            .oneshot(
                super::request::run_post(None, &uri, axum::http::Method::GET, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let e = response.into_body();
                let mut data = e.into_data_stream();
                while let Some(chunk) = data.next().await {
                    match chunk {
                        Ok(_data) => {}
                        Err(err) => {
                            assert!(false, "Error: {err:?}");
                        }
                    }
                }
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_download_coverart() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        let id = test_data::coverart_id().await.unwrap();

        let uri = super::util::format_url_with_value(
            soaricarus_api::callers::endpoints::DOWNLOADCOVERART,
            &id,
        )
        .await;

        match app
            .clone()
            .oneshot(
                super::request::run_post(None, &uri, axum::http::Method::GET, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let e = response.into_body();
                let mut data = e.into_data_stream();
                while let Some(chunk) = data.next().await {
                    match chunk {
                        Ok(_data) => {}
                        Err(err) => {
                            assert!(false, "Error: {err:?}");
                        }
                    }
                }
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    async fn get_test_data(
        song_directory: &String,
        song_filename: &String,
        coverart_directory: &String,
        coverart_filename: &String,
    ) -> Result<(Vec<u8>, Vec<u8>), std::io::Error> {
        let song = simodels::song::Song {
            directory: song_directory.clone(),
            filename: song_filename.clone(),
            ..Default::default()
        };

        let coverart = simodels::coverart::CoverArt {
            directory: coverart_directory.clone(),
            filename: coverart_filename.clone(),
            ..Default::default()
        };

        match simodels::io::to_data(&simodels::io::File::Song(song)) {
            Ok(song_data) => match simodels::io::to_data(&simodels::io::File::CoverArt(coverart)) {
                Ok(coverart_data) => Ok((song_data, coverart_data)),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }

    async fn save_test_again(
        song_directory: &String,
        song_filename: &String,
        song_data: Vec<u8>,
        coverart_directory: &String,
        coverart_filename: &String,
        coverart_data: Vec<u8>,
    ) -> Result<(), std::io::Error> {
        let song = simodels::song::Song {
            directory: song_directory.clone(),
            filename: song_filename.clone(),
            data: song_data,
            ..Default::default()
        };

        let coverart = simodels::coverart::CoverArt {
            directory: coverart_directory.clone(),
            filename: coverart_filename.clone(),
            data: coverart_data,
            ..Default::default()
        };

        match song.save_to_filesystem() {
            Ok(_) => match coverart.save_to_filesystem() {
                Ok(_) => Ok(()),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }

    #[tokio::test]
    async fn test_last_delete_song() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        let (id, (song_directory, song_filename), (cover_directory, cover_filename)) =
            test_data::other_song_id().await.unwrap();
        let (song_data, coverart_data) = get_test_data(
            &song_directory,
            &song_filename,
            &cover_directory,
            &cover_filename,
        )
        .await
        .unwrap();

        let uri =
            super::util::format_url_with_value(soaricarus_api::callers::endpoints::DELETESONG, &id)
                .await;

        match app
            .clone()
            .oneshot(
                super::request::run_post(None, &uri, axum::http::Method::DELETE, false)
                    .await
                    .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::song::response::delete_song::Response,
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Response has no data");

                let song_and_coverart = &resp.data[0];
                assert_eq!(
                    id, song_and_coverart.song.id,
                    "Song Ids do not match {id:?} {:?}",
                    song_and_coverart.song.id
                );

                match save_test_again(
                    &song_directory,
                    &song_filename,
                    song_data,
                    &cover_directory,
                    &cover_filename,
                    coverart_data,
                )
                .await
                {
                    Ok(_) => {}
                    Err(err) => {
                        assert!(false, "Error: {err:?}");
                    }
                }
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_get_all_songs() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;

        match app
            .clone()
            .oneshot(
                super::request::run_post(
                    None,
                    soaricarus_api::callers::endpoints::GETALLSONGS,
                    axum::http::Method::GET,
                    false,
                )
                .await
                .unwrap(),
            )
            .await
        {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::song::response::get_songs::Response,
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");

                let songs = &resp.data;
                assert_eq!(
                    2,
                    songs.len(),
                    "Returned song count does not match. Returned song count {:?} song count {}",
                    songs.len(),
                    2
                );
            }
            Err(err) => {
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_create_playback_queue() {
        let tm_pool = super::db_mgr::get_pool().await.unwrap();
        let db_name = super::db_mgr::generate_db_name().await;

        match super::db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = super::db_mgr::connect_to_db(&db_name).await.unwrap();
        super::db_mgr::migrations(&pool).await;

        let app = super::init::app(pool).await;
        let user_id = super::test_data::TEST_USER_ID;
        let device_type = super::test_data::DEVICE_TYPE;
        let name = super::test_data::NAME;

        match super::request::create_playback_queue(&app, name, device_type, &user_id).await {
            Ok(response) => {
                let resp = super::util::get_resp_data::<
                    soaricarus_api::callers::playback::queue::response::create_playback_queue::CreatePlaybackQueueResponse
                >(response)
                .await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = super::db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_get_playback_queue() {
        let tm_pool = db_mgr::get_pool().await.unwrap();
        let db_name = db_mgr::generate_db_name().await;

        match db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
        db_mgr::migrations(&pool).await;

        let app = init::app(pool).await;
        let user_id = outer_test_data::TEST_USER_ID;
        let device_type = outer_test_data::DEVICE_TYPE;
        let name = outer_test_data::NAME;

        use callers::playback::queue::response::GetPlaybackQueueResponse;
        use callers::playback::queue::response::create_playback_queue::CreatePlaybackQueueResponse;

        match request::create_playback_queue(&app, name, device_type, &user_id).await {
            Ok(response) => {
                let resp = util::get_resp_data::<CreatePlaybackQueueResponse>(response).await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                let playback_queue = &resp.data[0];
                let playback_queue_id = playback_queue.id;

                match request::get_playback_queue(&app, &playback_queue_id).await {
                    Ok(response) => {
                        let resp = util::get_resp_data::<GetPlaybackQueueResponse>(response).await;
                        assert_eq!(
                            false,
                            resp.data.is_empty(),
                            "Playback queue was created, but nothing returned"
                        );
                    }
                    Err(err) => {
                        eprintln!("Error: {err:?}");
                        assert!(false, "Error: {err:?}");
                    }
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_add_to_playback_queue() {
        let tm_pool = db_mgr::get_pool().await.unwrap();
        let db_name = db_mgr::generate_db_name().await;

        match db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
        db_mgr::migrations(&pool).await;

        let app = init::app(pool).await;
        let user_id = outer_test_data::TEST_USER_ID;
        let device_type = outer_test_data::DEVICE_TYPE;
        let name = outer_test_data::NAME;

        use callers::playback::queue::response::AddPlaybackQueueItemResponse;
        use callers::playback::queue::response::GetPlaybackQueueResponse;
        use callers::playback::queue::response::create_playback_queue::CreatePlaybackQueueResponse;

        match request::create_playback_queue(&app, name, device_type, &user_id).await {
            Ok(response) => {
                let resp = util::get_resp_data::<CreatePlaybackQueueResponse>(response).await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                let playback_queue = &resp.data[0];
                let playback_queue_id = playback_queue.id;

                match request::get_playback_queue(&app, &playback_queue_id).await {
                    Ok(response) => {
                        let resp = util::get_resp_data::<GetPlaybackQueueResponse>(response).await;
                        assert_eq!(
                            false,
                            resp.data.is_empty(),
                            "Playback queue was created, but nothing returned"
                        );

                        let song_id = super::test_data::TEST_SONG_ID;

                        match request::add_to_playback_queue(&app, &playback_queue_id, &song_id)
                            .await
                        {
                            Ok(response) => {
                                let resp =
                                    util::get_resp_data::<AddPlaybackQueueItemResponse>(response)
                                        .await;
                                assert_eq!(
                                    false,
                                    resp.data.is_empty(),
                                    "Playback queue item not added"
                                );
                            }
                            Err(err) => {
                                assert!(false, "Error: {err:?}");
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("Error: {err:?}");
                        assert!(false, "Error: {err:?}");
                    }
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_get_playback_queue_items() {
        let tm_pool = db_mgr::get_pool().await.unwrap();
        let db_name = db_mgr::generate_db_name().await;

        match db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
        db_mgr::migrations(&pool).await;

        let app = init::app(pool).await;
        let user_id = outer_test_data::TEST_USER_ID;
        let device_type = outer_test_data::DEVICE_TYPE;
        let name = outer_test_data::NAME;

        use callers::playback::queue::response::AddPlaybackQueueItemResponse;
        use callers::playback::queue::response::GetPlaybackQueueItemResponse;
        use callers::playback::queue::response::GetPlaybackQueueResponse;
        use callers::playback::queue::response::create_playback_queue::CreatePlaybackQueueResponse;

        match request::create_playback_queue(&app, name, device_type, &user_id).await {
            Ok(response) => {
                let resp = util::get_resp_data::<CreatePlaybackQueueResponse>(response).await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                let playback_queue = &resp.data[0];
                let playback_queue_id = playback_queue.id;

                match request::get_playback_queue(&app, &playback_queue_id).await {
                    Ok(response) => {
                        let resp = util::get_resp_data::<GetPlaybackQueueResponse>(response).await;
                        assert_eq!(
                            false,
                            resp.data.is_empty(),
                            "Playback queue was created, but nothing returned"
                        );

                        let song_id = super::test_data::TEST_SONG_ID;

                        match request::add_to_playback_queue(&app, &playback_queue_id, &song_id)
                            .await
                        {
                            Ok(response) => {
                                let resp =
                                    util::get_resp_data::<AddPlaybackQueueItemResponse>(response)
                                        .await;
                                assert_eq!(
                                    false,
                                    resp.data.is_empty(),
                                    "Playback queue item not added"
                                );

                                match request::get_playback_queue_item(&app, &playback_queue_id)
                                    .await
                                {
                                    Ok(response) => {
                                        let resp =
                                            util::get_resp_data::<GetPlaybackQueueItemResponse>(
                                                response,
                                            )
                                            .await;
                                        assert_eq!(
                                            false,
                                            resp.data.is_empty(),
                                            "Playback queue item not found"
                                        );
                                    }
                                    Err(err) => {
                                        assert!(false, "Error: {err:?}");
                                    }
                                }
                            }
                            Err(err) => {
                                assert!(false, "Error: {err:?}");
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("Error: {err:?}");
                        assert!(false, "Error: {err:?}");
                    }
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
    }

    #[tokio::test]
    async fn test_clear_playback_queue() {
        let tm_pool = db_mgr::get_pool().await.unwrap();
        let db_name = db_mgr::generate_db_name().await;

        match db_mgr::create_database(&tm_pool, &db_name).await {
            Ok(_) => {
                println!("Success");
            }
            Err(err) => {
                assert!(false, "Error: {:?}", err);
            }
        }

        let pool = db_mgr::connect_to_db(&db_name).await.unwrap();
        db_mgr::migrations(&pool).await;

        let app = init::app(pool).await;
        let user_id = outer_test_data::TEST_USER_ID;
        let device_type = outer_test_data::DEVICE_TYPE;
        let name = outer_test_data::NAME;

        use callers::playback::queue::response::AddPlaybackQueueItemResponse;
        use callers::playback::queue::response::ClearPlaybackQueueResponse;
        use callers::playback::queue::response::GetPlaybackQueueItemResponse;
        use callers::playback::queue::response::GetPlaybackQueueResponse;
        use callers::playback::queue::response::create_playback_queue::CreatePlaybackQueueResponse;

        match request::create_playback_queue(&app, name, device_type, &user_id).await {
            Ok(response) => {
                let resp = util::get_resp_data::<CreatePlaybackQueueResponse>(response).await;
                assert_eq!(false, resp.data.is_empty(), "Should not be empty");
                let playback_queue = &resp.data[0];
                let playback_queue_id = playback_queue.id;

                match request::get_playback_queue(&app, &playback_queue_id).await {
                    Ok(response) => {
                        let resp = util::get_resp_data::<GetPlaybackQueueResponse>(response).await;
                        assert_eq!(
                            false,
                            resp.data.is_empty(),
                            "Playback queue was created, but nothing returned"
                        );

                        let song_id = super::test_data::TEST_SONG_ID;

                        match request::add_to_playback_queue(&app, &playback_queue_id, &song_id)
                            .await
                        {
                            Ok(response) => {
                                let resp =
                                    util::get_resp_data::<AddPlaybackQueueItemResponse>(response)
                                        .await;
                                assert_eq!(
                                    false,
                                    resp.data.is_empty(),
                                    "Playback queue item not added"
                                );

                                match request::get_playback_queue_item(&app, &playback_queue_id)
                                    .await
                                {
                                    Ok(response) => {
                                        let resp =
                                            util::get_resp_data::<GetPlaybackQueueItemResponse>(
                                                response,
                                            )
                                            .await;
                                        assert_eq!(
                                            false,
                                            resp.data.is_empty(),
                                            "Playback queue item not found"
                                        );

                                        match request::clear_playback_queue(
                                            &app,
                                            &playback_queue_id,
                                        )
                                        .await
                                        {
                                            Ok(response) => {
                                                let resp = util::get_resp_data::<
                                                    ClearPlaybackQueueResponse,
                                                >(
                                                    response
                                                )
                                                .await;
                                                assert_eq!(
                                                    false,
                                                    resp.data.is_empty(),
                                                    "Should have returned the queue after clearing"
                                                );
                                            }
                                            Err(err) => {
                                                assert!(false, "Error: {err:?}");
                                            }
                                        }
                                    }
                                    Err(err) => {
                                        assert!(false, "Error: {err:?}");
                                    }
                                }
                            }
                            Err(err) => {
                                assert!(false, "Error: {err:?}");
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("Error: {err:?}");
                        assert!(false, "Error: {err:?}");
                    }
                }
            }
            Err(err) => {
                eprintln!("Error: {err:?}");
                assert!(false, "Error: {err:?}");
            }
        }

        let _ = db_mgr::drop_database(&tm_pool, &db_name).await;
    }
}
