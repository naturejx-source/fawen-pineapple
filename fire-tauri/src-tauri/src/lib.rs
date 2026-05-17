use tauri::command;
use tauri::Manager;
use chrono::{Local, Timelike, Utc};
use std::sync::Mutex;
use std::path::PathBuf;
use std::fs;

use fire_codec::{bytes_to_base32_cangjie, bytes_to_base64_hexagram, sha3_hash};
use fire_meihua::generate_id;
use fire_particle::ParticleNetwork;
use fire_vdf::TimeCapsule;
use sha3::{Sha3_256, Digest};
use serde::{Serialize, Deserialize};

mod wordlist;
use wordlist::*;

#[derive(Serialize, Deserialize, Clone)]
struct WalletData {
    secret_key: String,
    public_key: String,
    cangjie_id: String,
    hexagram_id: String,
    cant_address: String,
    seed_phrase: String,
    balance: u64,
    transactions: Vec<WalletTx>,
    created_at: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct WalletTx {
    tx_type: String,
    to: String,
    amount: u64,
    hash: String,
    timestamp: String,
}

struct AppState {
    taps: u32,
    network: Option<ParticleNetwork>,
}

fn derive_pubkey(sk: &[u8]) -> Vec<u8> {
    let mut pad = vec![0u8; 32];
    let prefix = b"fire:dao:pk:";
    pad[..prefix.len()].copy_from_slice(prefix);
    let mut hasher = Sha3_256::new();
    hasher.update(&pad);
    hasher.update(sk);
    hasher.finalize().to_vec()
}

fn wallet_path(app: &tauri::AppHandle) -> PathBuf {
    let dir = app.path().app_data_dir().unwrap();
    fs::create_dir_all(&dir).ok();
    dir.join("wallet.json")
}

fn load_wallet_file(app: &tauri::AppHandle) -> Option<WalletData> {
    let path = wallet_path(app);
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

fn save_wallet_file(app: &tauri::AppHandle, wallet: &WalletData) -> bool {
    let path = wallet_path(app);
    match serde_json::to_string_pretty(wallet) {
        Ok(json) => fs::write(path, json).is_ok(),
        Err(_) => false,
    }
}

#[command]
fn tap_logic(state: tauri::State<Mutex<AppState>>) -> String {
    let mut s = state.lock().unwrap();
    s.taps += 1;
    let taps = s.taps;

    let sounds = ["哚","嘡","篬","叩","噹"];
    let sound = sounds[(taps as usize) % sounds.len()];

    if taps < 3 {
        return format!("{}~ ({})", sound, taps);
    }

    let now = Local::now();
    let hour = now.hour();
    let minute = now.minute();
    let ms = (now.timestamp_millis() % 100000) as u64;

    let result = generate_id(taps, hour, minute, ms);

    if taps >= 7 {
        s.taps = 0;
        return format!("够啲！{} | {}×{}", result.display_id, result.life, result.emotion);
    }

    format!("{} | {}×{}", result.display_id, result.life, result.emotion)
}

#[command]
fn encrypt_data(data: String) -> String {
    let net = ParticleNetwork::new(data.as_bytes());
    let status = net.status();
    let hash = fire_codec::sha3_hash(data.as_bytes());
    let cid = bytes_to_base32_cangjie(&hash[..20]);
    serde_json::json!({
        "cid": cid,
        "particles": status.alive_particles,
        "generation": status.generation,
        "intact": status.intact,
    }).to_string()
}

#[command]
fn attack_particle(state: tauri::State<Mutex<AppState>>, index: usize) -> String {
    let mut s = state.lock().unwrap();
    if s.network.is_none() {
        return "No network active".into();
    }
    let net = s.network.as_mut().unwrap();
    let result = net.on_observed(index);
    serde_json::json!({
        "success": result.success,
        "message": result.message,
        "new_particles": result.new_particles,
        "decoys": result.decoys_created,
        "alive": net.status().alive_particles,
        "intact": net.verify(),
    }).to_string()
}

#[command]
fn lock_capsule(data: String, years: Option<u32>) -> String {
    let seed = format!("fire-tauri-{}", chrono::Utc::now().timestamp());
    let capsule = if years.unwrap_or(0) == 0 {
        TimeCapsule::lock_demo(data.as_bytes(), seed.as_bytes())
    } else {
        TimeCapsule::lock(data.as_bytes(), years, seed.as_bytes())
    };
    let info = capsule.info();
    serde_json::json!({
        "lock_years": info.lock_years,
        "iterations": info.iterations,
        "unlock_at": info.unlock_at,
        "encrypted_size": info.encrypted_size,
        "looks_like_noise": info.looks_like_noise,
    }).to_string()
}

#[command]
fn cangjie_hash(data: String) -> String {
    let hash = sha3_hash(data.as_bytes());
    let cid = bytes_to_base32_cangjie(&hash[..20]);
    serde_json::json!({
        "sha3": hex::encode(&hash),
        "cangjie_cid": cid,
    }).to_string()
}

#[command]
fn generate_wallet(app: tauri::AppHandle) -> String {
    if load_wallet_file(&app).is_some() {
        return serde_json::json!({
            "ok": false,
            "boss": "你已經有錢包啦！想開新嘅？先去刪咗舊嗰個",
        }).to_string();
    }
    let mut sk = [0u8; 32];
    use rand::RngCore;
    rand::thread_rng().fill_bytes(&mut sk);
    let pk = derive_pubkey(&sk);
    let cangjie_id = bytes_to_base32_cangjie(&pk[..20]);
    let hexagram_id = bytes_to_base64_hexagram(&pk[..18]);
    let cant_address = cantwords_to_address(&pk, 6);
    let seed_phrase = cantwords_to_full(&sk);

    let wallet = WalletData {
        secret_key: hex::encode(&sk),
        public_key: hex::encode(&pk),
        cangjie_id: cangjie_id.clone(),
        hexagram_id: hexagram_id.clone(),
        cant_address: cant_address.clone(),
        seed_phrase: seed_phrase.clone(),
        balance: 0,
        transactions: vec![],
        created_at: Utc::now().to_rfc3339(),
    };
    save_wallet_file(&app, &wallet);
    serde_json::json!({
        "ok": true,
        "boss": boss_says(&BOSS_WALLET_CREATED),
        "cant_address": cant_address,
        "seed_phrase": seed_phrase,
        "cangjie_id": cangjie_id,
        "hexagram_id": hexagram_id,
    }).to_string()
}

#[command]
fn load_wallet(app: tauri::AppHandle) -> String {
    match load_wallet_file(&app) {
        Some(w) => serde_json::json!({
            "ok": true,
            "boss": boss_says(&BOSS_GREETINGS),
            "cant_address": w.cant_address,
            "cangjie_id": w.cangjie_id,
            "hexagram_id": w.hexagram_id,
            "balance": w.balance,
            "tx_count": w.transactions.len(),
            "created_at": w.created_at,
        }).to_string(),
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包？去開個先啦，企喺度做乜",
        }).to_string(),
    }
}

#[command]
fn wallet_sign(app: tauri::AppHandle, data: String) -> String {
    match load_wallet_file(&app) {
        Some(w) => {
            let sk_bytes = hex::decode(&w.secret_key).unwrap();
            let mut hasher = Sha3_256::new();
            hasher.update(&sk_bytes);
            hasher.update(data.as_bytes());
            let sig = hasher.finalize();
            let sig_hex = hex::encode(sig);
            let sig_cant = cantwords_to_address(&sig, 4);
            serde_json::json!({
                "ok": true,
                "boss": "簽咗名啦，唔好搞咁多嘢",
                "signature": sig_hex,
                "sig_cant": sig_cant,
            }).to_string()
        }
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包點簽名啊？開個先啦",
        }).to_string(),
    }
}

#[command]
fn wallet_balance(app: tauri::AppHandle) -> String {
    match load_wallet_file(&app) {
        Some(w) => serde_json::json!({
            "ok": true,
            "boss": boss_says(&BOSS_BALANCE),
            "balance": w.balance,
            "cant_address": w.cant_address,
        }).to_string(),
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包你睇咩balance啊",
        }).to_string(),
    }
}

#[command]
fn wallet_transfer(app: tauri::AppHandle, to: String, amount: u64) -> String {
    match load_wallet_file(&app) {
        Some(mut w) => {
            if w.balance < amount {
                return serde_json::json!({
                    "ok": false,
                    "boss": boss_says(&BOSS_NO_MONEY),
                    "balance": w.balance,
                }).to_string();
            }
            w.balance -= amount;
            let tx_data = format!("{}:{}:{}", w.public_key, to, amount);
            let tx_hash = hex::encode(sha3_hash(tx_data.as_bytes()));
            let tx = WalletTx {
                tx_type: "transfer".into(),
                to: to.clone(),
                amount,
                hash: tx_hash.clone(),
                timestamp: Utc::now().to_rfc3339(),
            };
            w.transactions.push(tx);
            save_wallet_file(&app, &w);
            serde_json::json!({
                "ok": true,
                "boss": boss_says(&BOSS_TRANSFER),
                "tx_hash": tx_hash,
                "remaining_balance": w.balance,
            }).to_string()
        }
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包你轉咩帳啊",
        }).to_string(),
    }
}

#[command]
fn wallet_receive(app: tauri::AppHandle, from: String, amount: u64) -> String {
    match load_wallet_file(&app) {
        Some(mut w) => {
            w.balance += amount;
            let tx_data = format!("{}:{}:{}", from, w.public_key, amount);
            let tx_hash = hex::encode(sha3_hash(tx_data.as_bytes()));
            let tx = WalletTx {
                tx_type: "receive".into(),
                to: w.public_key.clone(),
                amount,
                hash: tx_hash.clone(),
                timestamp: Utc::now().to_rfc3339(),
            };
            w.transactions.push(tx);
            save_wallet_file(&app, &w);
            serde_json::json!({
                "ok": true,
                "boss": "有人俾錢你喎，算你好彩",
                "tx_hash": tx_hash,
                "new_balance": w.balance,
            }).to_string()
        }
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包點收錢啊",
        }).to_string(),
    }
}

#[command]
fn wallet_history(app: tauri::AppHandle) -> String {
    match load_wallet_file(&app) {
        Some(w) => {
            let recent: Vec<_> = w.transactions.iter().rev().take(20).collect();
            serde_json::json!({
                "ok": true,
                "boss": "你嘅帳單喺度，自己睇啦",
                "transactions": recent,
                "total": w.transactions.len(),
            }).to_string()
        }
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包邊有帳單睇",
        }).to_string(),
    }
}

#[command]
fn create_address(app: tauri::AppHandle, sentence: String) -> String {
    match load_wallet_file(&app) {
        Some(mut w) => {
            let sk_bytes = hex::decode(&w.secret_key).unwrap();
            let (fire_addr, card_addr, mappings) = create_unified_address(&sentence, &sk_bytes);
            if fire_addr.is_empty() {
                return serde_json::json!({
                    "ok": false,
                    "boss": "你都冇揀字喎，揀幾個先啦",
                    "suggestions": PICK_SUGGESTIONS,
                }).to_string();
            }
            let mapping_display: Vec<serde_json::Value> = mappings.iter()
                .map(|(eng, cant)| serde_json::json!({"eng": eng, "cant": cant}))
                .collect();
            w.cant_address = fire_addr.clone();
            save_wallet_file(&app, &w);
            serde_json::json!({
                "ok": true,
                "boss": boss_says(&BOSS_ADDRESS_CREATED),
                "fire_address": fire_addr,
                "card_address": card_addr,
                "input": sentence,
                "transliterations": mapping_display,
            }).to_string()
        }
        None => serde_json::json!({
            "ok": false,
            "boss": "冇錢包點整地址啊？開個先啦",
        }).to_string(),
    }
}

#[command]
fn transliterate_preview(sentence: String) -> String {
    let (result, mappings) = transliterate_sentence(&sentence);
    let mapping_display: Vec<serde_json::Value> = mappings.iter()
        .map(|(eng, cant)| serde_json::json!({"eng": eng, "cant": cant}))
        .collect();
    serde_json::json!({
        "ok": true,
        "boss": "你講嘢中英夾雜喎…我幫你翻譯埋",
        "original": sentence,
        "transliterated": result,
        "mappings": mapping_display,
    }).to_string()
}

#[command]
fn get_pick_suggestions() -> String {
    serde_json::json!({
        "suggestions": PICK_SUGGESTIONS,
        "boss": boss_says(&BOSS_GREETINGS),
    }).to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(AppState {
            taps: 0,
            network: None,
        }))
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tap_logic,
            encrypt_data,
            attack_particle,
            lock_capsule,
            cangjie_hash,
            generate_wallet,
            load_wallet,
            wallet_sign,
            wallet_balance,
            wallet_transfer,
            wallet_receive,
            wallet_history,
            create_address,
            transliterate_preview,
            get_pick_suggestions,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
