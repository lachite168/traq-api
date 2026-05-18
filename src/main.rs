use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use std::env;

// ==========================================
// 変更設定：以下のUUIDを任意の文字列に変更してください
// ==========================================
const MESSAGE_ID: &str = "019e2682-0af4-7f0f-851d-9c1acaf93219";
const STAMP_ID: &str = "1c891de7-e68c-4aa5-9cce-28f0ca74522c";
// ==========================================

const BASE_URL: &str = "https://q.trap.jp/api/v3";

#[tokio::main]
async fn main() -> Result<()> {
    // .envファイルから環境変数を読み込む
    dotenvy::dotenv().ok();

    let username = env::var("TRAQ_USERNAME").context("TRAQ_USERNAME must be set in .env")?;
    let password = env::var("TRAQ_PASSWORD").context("TRAQ_PASSWORD must be set in .env")?;

    // cookie_store(true) を設定することで、ログイン時の Cookie (r_session) を自動で保持・送信してくれる
    let client = Client::builder()
        .cookie_store(true)
        .build()
        .context("Failed to build HTTP client")?;

    // 1. ログイン処理
    println!("Logging in as {}...", username);
    login(&client, &username, &password).await?;
    println!("✅ Login successful.");

    // 2. スタンプを押す処理
    println!("Adding stamp...");
    add_stamp(&client, MESSAGE_ID, STAMP_ID).await?;
    println!("✅ Stamp added successfully!");

    Ok(())
}

/// traQにログインしてセッションCookieを取得する
async fn login(client: &Client, username: &str, password: &str) -> Result<()> {
    let login_url = format!("{}/login", BASE_URL);
    let payload = json!({
        "name": username,
        "password": password
    });

    let res = client
        .post(&login_url)
        .json(&payload)
        .send()
        .await
        .context("Failed to send login request")?;

    if !res.status().is_success() {
        let status = res.status();
        let error_text = res.text().await.unwrap_or_default();
        anyhow::bail!("Login failed: {} - {}", status, error_text);
    }

    Ok(())
}

/// 指定したメッセージにスタンプを押す
async fn add_stamp(client: &Client, message_id: &str, stamp_id: &str) -> Result<()> {
    let stamp_url = format!("{}/messages/{}/stamps/{}", BASE_URL, message_id, stamp_id);
    let payload = json!({
        "count": 1
    });

    let res = client
        .post(&stamp_url)
        .json(&payload)
        .send()
        .await
        .context("Failed to send stamp request")?;

    if !res.status().is_success() {
        let status = res.status();
        let error_text = res.text().await.unwrap_or_default();
        anyhow::bail!("Failed to add stamp: {} - {}", status, error_text);
    }

    Ok(())
}
