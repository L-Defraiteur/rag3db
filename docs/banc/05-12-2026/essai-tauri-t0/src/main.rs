//! **Essai T0** (5 décembre 2026) : l'IDE de rag3weaver dans la vue web de Tauri, WebKitGTK sous Linux. La coquille lit
//! l'adresse et le jeton d'un hôte jetable (`T0_HOTE`, un JSON `{address, token}`), ouvre `{address}/ide/entrer?jeton=`
//! en URL externe, sans IPC accordée à cette page, et y injecte une sonde par le script d'init. La sonde relève ce que
//! la page trouve et ne trouve pas, puis poste son relevé à un écouteur local de la coquille (`127.0.0.1`, port libre),
//! qui l'écrit dans `T0_RELEVE` et ferme l'application. Une borne (`T0_BORNE_S`, 90 s) ferme sans relevé.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

const SONDE: &str = include_str!("sonde.js");

fn main() {
    let depart = Instant::now();
    let hote: serde_json::Value = serde_json::from_slice(&std::fs::read(std::env::var("T0_HOTE").expect("T0_HOTE")).expect("le fichier de l'hôte")).expect("JSON");
    let adresse = hote["address"].as_str().expect("address").trim_end_matches('/').to_string();
    let jeton = hote["token"].as_str().expect("token").to_string();
    let releve = std::env::var("T0_RELEVE").expect("T0_RELEVE");
    let borne: u64 = std::env::var("T0_BORNE_S").ok().and_then(|v| v.parse().ok()).unwrap_or(90);

    // L'écouteur du relevé : un seul POST, avec les en-têtes CORS que la page (une autre origine) demande.
    let ecoute = std::net::TcpListener::bind("127.0.0.1:0").expect("l'écouteur");
    let port = ecoute.local_addr().unwrap().port();
    let sonde = SONDE.replace("__PORT__", &port.to_string()).replace("__DEPART_MS__", &depart.elapsed().as_millis().to_string());
    let url = format!("{adresse}/ide/entrer?jeton={jeton}");

    tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            let releve = releve.clone();
            std::thread::spawn(move || {
                for flux in ecoute.incoming().flatten() {
                    let mut flux = flux;
                    let _ = flux.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut tampon = Vec::new();
                    let mut morceau = [0u8; 65536];
                    loop {
                        match flux.read(&mut morceau) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
                                tampon.extend_from_slice(&morceau[..n]);
                                let texte = String::from_utf8_lossy(&tampon);
                                if let Some(i) = texte.find("\r\n\r\n") {
                                    let longueur = texte[..i].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap_or(0))).unwrap_or(0);
                                    if tampon.len() >= i + 4 + longueur {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    let texte = String::from_utf8_lossy(&tampon).to_string();
                    let cors = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, OPTIONS\r\nAccess-Control-Allow-Headers: content-type\r\n";
                    if texte.starts_with("OPTIONS") {
                        let _ = flux.write_all(format!("HTTP/1.1 204 No Content\r\n{cors}Content-Length: 0\r\n\r\n").as_bytes());
                        continue;
                    }
                    let corps = texte.split_once("\r\n\r\n").map(|(_, c)| c.to_string()).unwrap_or_default();
                    let _ = flux.write_all(format!("HTTP/1.1 200 OK\r\n{cors}Content-Length: 2\r\n\r\nok").as_bytes());
                    let mut v: serde_json::Value = serde_json::from_str(&corps).unwrap_or(serde_json::json!({"illisible": corps}));
                    v["coquille"] = serde_json::json!({"recu_apres_ms": depart.elapsed().as_millis() as u64, "binaire": std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len())});
                    let _ = std::fs::write(&releve, serde_json::to_vec_pretty(&v).unwrap());
                    handle.exit(0);
                    return;
                }
            });
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(borne));
                eprintln!("[essai-t0] borne de {borne} s atteinte sans relevé");
                handle.exit(2);
            });
            tauri::WebviewWindowBuilder::new(app, "ide", tauri::WebviewUrl::External(url.parse().expect("l'URL de l'IDE")))
                .title("essai T0 — l'IDE sous WebKitGTK")
                .inner_size(1600.0, 1000.0)
                .initialization_script(&sonde)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("la coquille");
}
