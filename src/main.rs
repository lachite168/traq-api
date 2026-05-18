use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::json;
use std::env;
use tokio::time::{Duration, interval};

// ==========================================
// 変更設定①：対象のUUID
// ==========================================
const MESSAGE_ID: &str = "019e2682-0af4-7f0f-851d-9c1acaf93219";
const STAMP_ID: &str = "6308a443-69f0-45e5-866f-56cc2c93578f";

// ==========================================
// 変更設定②：スタンプの数と実行ペース
// ==========================================
const STAMP_COUNT_PER_REQUEST: i32 = 100; // 1回に押すスタンプの数 (API仕様上の最大値は100です)
const TOTAL_REPETITIONS: usize = 100; // リクエストを繰り返す回数
const REQUESTS_PER_SECOND: u64 = 20; // 1秒間にAPIを叩く回数 (今回は20回)
// ==========================================

const BASE_URL: &str = "https://q.trap.jp/api/v3";

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let username = env::var("TRAQ_USERNAME").context("TRAQ_USERNAME must be set in .env")?;
    let password = env::var("TRAQ_PASSWORD").context("TRAQ_PASSWORD must be set in .env")?;

    let client = Client::builder()
        .cookie_store(true)
        .build()
        .context("Failed to build HTTP client")?;

    // 1. ログイン処理
    println!("Logging in as {}...", username);
    login(&client, &username, &password).await?;
    println!("✅ Login successful.");

    // 2. スタンプ連打処理
    println!(
        "🚀 Starting stamp barrage: {} stamps per request, {} times (Total: {} stamps)",
        STAMP_COUNT_PER_REQUEST,
        TOTAL_REPETITIONS,
        STAMP_COUNT_PER_REQUEST as usize * TOTAL_REPETITIONS
    );
    println!("⏱️ Rate limit: {} requests per second", REQUESTS_PER_SECOND);

    // 指定した間隔（今回は1000ms / 20回 = 50ms）でタイマーを刻むtickerを作成
    let mut ticker = interval(Duration::from_millis(1000 / REQUESTS_PER_SECOND));

    for i in 1..=TOTAL_REPETITIONS {
        // 次の「50msのタイミング」が来るまでここで待機する
        ticker.tick().await;

        match add_stamp(&client, MESSAGE_ID, STAMP_ID, STAMP_COUNT_PER_REQUEST).await {
            Ok(_) => {
                // ログが流れないように、100回に1回（または最後の1回）だけ進捗を表示する
                if i % 100 == 0 || i == TOTAL_REPETITIONS {
                    println!(
                        "✅ Progress: {} / {} requests completed.",
                        i, TOTAL_REPETITIONS
                    );
                }
            }
            Err(e) => {
                // エラーが起きてもプログラム全体は止めず、エラー内容だけを出力して次へ進む
                eprintln!("❌ Error on request {}: {}", i, e);
            }
        }
    }

    println!("🎉 All requests finished!");
    Ok(())
}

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

// 引数に count を追加し、リクエストごとに指定できるように変更
async fn add_stamp(client: &Client, message_id: &str, stamp_id: &str, count: i32) -> Result<()> {
    let stamp_url = format!("{}/messages/{}/stamps/{}", BASE_URL, message_id, stamp_id);
    let payload = json!({
        "count": count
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
