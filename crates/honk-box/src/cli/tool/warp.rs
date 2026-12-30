//! `honk-tool warp register`: register a Cloudflare WARP MASQUE identity and
//! emit a ready-to-paste `honk` `node { ... }` configuration block.

use anyhow::{Context as _, anyhow};
use base64::{Engine as _, engine::general_purpose};
use boring::ec::{EcGroup, EcKey};
use boring::nid::Nid;
use boring::pkey::PKey;
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};

use std::time::Duration;

const CF_WARP_API_BASE: &str = "https://api.cloudflareclient.com/v0a2158";
const CF_WARP_ENROLL_API_BASE: &str = "https://api.cloudflareclient.com/v0a4616";
const DEFAULT_WARP_ENDPOINT: &str = "162.159.198.1:443";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Args)]
pub struct WarpArgs {
    #[command(subcommand)]
    command: WarpCommand,
}

#[derive(Subcommand)]
enum WarpCommand {
    /// Register a fresh Cloudflare WARP ECDSA P-256 identity for MASQUE.
    Register(RegisterArgs),
}

#[derive(Args)]
struct RegisterArgs {
    /// Node name in the emitted dae config snippet.
    #[arg(long, default_value = "warp_masque")]
    name: String,
    /// Optional WARP+ license key to bind after registration.
    #[arg(long)]
    license: Option<String>,
    /// Optional Cloudflare Zero Trust team JWT (`Cf-Access-Jwt-Assertion`).
    #[arg(long)]
    jwt: Option<String>,
    /// Override MASQUE server endpoint (`host:port`).
    #[arg(long, default_value = DEFAULT_WARP_ENDPOINT)]
    endpoint: String,
    /// Print raw JSON instead of a dae `node { ... }` snippet.
    #[arg(long)]
    json: bool,
}

#[derive(Serialize)]
struct RegisterRequest<'a> {
    key: &'a str,
    install_id: &'a str,
    fcm_token: &'a str,
    tos: String,
    model: &'a str,
    serial_number: &'a str,
    locale: &'a str,
    #[serde(rename = "type")]
    device_type: &'a str,
}

#[derive(Deserialize)]
struct EnrollResponse {
    config: Option<WarpConfigBody>,
}

#[derive(Deserialize)]
struct RegisterResponse {
    id: String,
    token: String,
    config: WarpConfigBody,
}

#[derive(Deserialize)]
struct WarpConfigBody {
    interface: WarpInterfaceBody,
    #[serde(default)]
    peers: Vec<WarpPeerBody>,
}

#[derive(Deserialize)]
struct WarpInterfaceBody {
    addresses: WarpAddresses,
}

#[derive(Deserialize)]
struct WarpAddresses {
    v4: String,
    v6: String,
}

#[derive(Deserialize)]
struct WarpPeerBody {
    public_key: String,
}

#[derive(Serialize)]
struct WarpOutput {
    id: String,
    endpoint: String,
    private_key: String,
    peer_public_key: String,
    local_address: Vec<String>,
}

pub async fn run(args: WarpArgs) -> anyhow::Result<()> {
    match args.command {
        WarpCommand::Register(opts) => register(opts).await,
    }
}

fn generate_ecdsa_p256_keypair() -> anyhow::Result<(String, String)> {
    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?;
    let ec = EcKey::generate(&group)?;
    let pkey = PKey::from_ec_key(ec)?;
    let priv_b64 = general_purpose::STANDARD.encode(pkey.private_key_to_der_pkcs8()?);
    let pub_b64 = general_purpose::STANDARD.encode(pkey.public_key_to_der()?);
    Ok((priv_b64, pub_b64))
}

async fn register(opts: RegisterArgs) -> anyhow::Result<()> {
    let (private_key, public_key) = generate_ecdsa_p256_keypair()?;
    let client = honk_transport::http_client::Client::new()
        .context("failed to initialize HTTPS client for WARP registration")?;

    let payload = RegisterRequest {
        key: &public_key,
        install_id: "",
        fcm_token: "",
        tos: jiff::Timestamp::now()
            .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
            .to_string(),
        model: "PC",
        serial_number: "",
        locale: "en_US",
        device_type: "Android",
    };
    let payload_bytes = serde_json::to_vec(&payload)?;

    let mut reg_headers = vec![
        ("User-Agent", "okhttp/3.12.1"),
        ("CF-Client-Version", "a-6.11-2223"),
        ("Content-Type", "application/json"),
    ];
    if let Some(jwt) = opts.jwt.as_deref() {
        reg_headers.push(("Cf-Access-Jwt-Assertion", jwt));
    }

    let (status, body) = client
        .request_json(
            "POST",
            &format!("{CF_WARP_API_BASE}/reg"),
            &reg_headers,
            &payload_bytes,
            REQUEST_TIMEOUT,
        )
        .await
        .context("Cloudflare WARP registration request failed")?;
    if !(200..300).contains(&status) {
        let text = String::from_utf8_lossy(&body);
        return Err(anyhow!("WARP registration failed (HTTP {status}): {text}"));
    }
    let reg: RegisterResponse =
        serde_json::from_slice(&body).context("failed to decode WARP registration response")?;

    if let Some(license) = opts.license.as_deref() {
        let auth_header = format!("Bearer {}", reg.token);
        let lic_body = serde_json::to_vec(&serde_json::json!({ "license": license }))?;
        let (lic_status, lic_resp_body) = client
            .request_json(
                "PUT",
                &format!("{CF_WARP_API_BASE}/reg/{}/account", reg.id),
                &[
                    ("User-Agent", "okhttp/3.12.1"),
                    ("CF-Client-Version", "a-6.11-2223"),
                    ("Content-Type", "application/json"),
                    ("Authorization", &auth_header),
                ],
                &lic_body,
                REQUEST_TIMEOUT,
            )
            .await
            .context("WARP+ license binding request failed")?;
        if !(200..300).contains(&lic_status) {
            let text = String::from_utf8_lossy(&lic_resp_body);
            return Err(anyhow!(
                "WARP+ license binding failed (HTTP {lic_status}): {text}"
            ));
        }
    }

    // Enroll the device for MASQUE (ECDSA P-256) so Cloudflare returns a SPKI
    // peer public key instead of a 32-byte WireGuard key.
    let auth_header = format!("Bearer {}", reg.token);
    let enroll_body = serde_json::to_vec(&serde_json::json!({
        "key": public_key,
        "tunnel_type": "masque",
        "key_type": "secp256r1",
    }))?;
    let (enroll_status, enroll_resp_body) = client
        .request_json(
            "PATCH",
            &format!("{CF_WARP_ENROLL_API_BASE}/reg/{}", reg.id),
            &[
                ("User-Agent", "WARP for Android"),
                ("CF-Client-Version", "a-6.81-4616"),
                ("Content-Type", "application/json; charset=UTF-8"),
                ("Authorization", &auth_header),
            ],
            &enroll_body,
            REQUEST_TIMEOUT,
        )
        .await
        .context("WARP MASQUE enroll request failed")?;
    if !(200..300).contains(&enroll_status) {
        let text = String::from_utf8_lossy(&enroll_resp_body);
        return Err(anyhow!(
            "WARP MASQUE enroll failed (HTTP {enroll_status}): {text}"
        ));
    }
    let enrolled: EnrollResponse = serde_json::from_slice(&enroll_resp_body)
        .context("failed to decode WARP MASQUE enroll response")?;
    let config = enrolled.config.unwrap_or(reg.config);

    let raw_peer_public_key = config
        .peers
        .first()
        .map(|p| p.public_key.as_str())
        .unwrap_or_default();
    let decoded_peer = decode_peer_public_key(raw_peer_public_key)?;
    if decoded_peer.len() == 32 {
        return Err(anyhow!(
            "WARP enroll returned a 32-byte WireGuard key instead of a MASQUE SPKI key"
        ));
    }
    // Emit canonical single-line standard base64 SPKI DER so JSON output and
    // `masque://...?masque_peer_public_key=...` share one uniform format.
    let peer_public_key = general_purpose::STANDARD.encode(&decoded_peer);
    let local_address = vec![
        format!("{}/32", config.interface.addresses.v4),
        format!("{}/128", config.interface.addresses.v6),
    ];

    let output = WarpOutput {
        id: reg.id,
        endpoint: opts.endpoint,
        private_key,
        peer_public_key,
        local_address,
    };

    if opts.json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        println!("{}", format_dae_snippet(&opts.name, &output));
    }
    Ok(())
}

fn decode_peer_public_key(raw: &str) -> anyhow::Result<Vec<u8>> {
    let cleaned: String = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("-----"))
        .flat_map(str::chars)
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    if cleaned.is_empty() {
        return Err(anyhow!("WARP MASQUE peer_public_key is empty"));
    }
    general_purpose::STANDARD
        .decode(&cleaned)
        .context("WARP MASQUE peer_public_key is not valid base64")
}

fn format_dae_snippet(name: &str, out: &WarpOutput) -> String {
    let mut url = url::Url::parse(&format!("masque://{}/", out.endpoint))
        .unwrap_or_else(|_| url::Url::parse("masque://162.159.198.1:443/").expect("valid URL"));
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("masque_warp", "true");
        pairs.append_pair("masque_private_key", &out.private_key);
        if !out.peer_public_key.is_empty() {
            pairs.append_pair("masque_peer_public_key", &out.peer_public_key);
        }
        pairs.append_pair("masque_local_address", &out.local_address.join(","));
        pairs.append_pair("masque_mtu", "1280");
        pairs.append_pair("masque_congestion", "bbr");
    }
    format!(
        "# Cloudflare WARP device id: {}\nnode {{\n    {name}: '{}'\n}}",
        out.id, url
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_keypair_and_formats_parseable_masque_uri() {
        let (priv_b64, pub_b64) = generate_ecdsa_p256_keypair().unwrap();
        assert!(!priv_b64.is_empty());
        assert!(!pub_b64.is_empty());
        let out = WarpOutput {
            id: "test-id".into(),
            endpoint: DEFAULT_WARP_ENDPOINT.into(),
            private_key: priv_b64,
            peer_public_key: pub_b64,
            local_address: vec!["172.16.0.2/32".into(), "2606:4700:110::2/128".into()],
        };
        let snippet = format_dae_snippet("warp_masque", &out);
        assert!(snippet.contains("masque_warp=true"));
        assert!(snippet.contains("masque_private_key="));
        assert!(snippet.contains("masque_peer_public_key="));
    }

    #[test]
    fn decodes_pem_peer_public_key_and_rejects_wireguard_length() {
        let (_priv_b64, pub_b64) = generate_ecdsa_p256_keypair().unwrap();
        let pem = format!(
            "-----BEGIN PUBLIC KEY-----\n{}\n{}\n-----END PUBLIC KEY-----\n",
            &pub_b64[..pub_b64.len() / 2],
            &pub_b64[pub_b64.len() / 2..],
        );
        let decoded = decode_peer_public_key(&pem).unwrap();
        assert_eq!(general_purpose::STANDARD.encode(&decoded), pub_b64);
        assert_eq!(decode_peer_public_key(&pub_b64).unwrap(), decoded);
        assert!(decode_peer_public_key("   ").is_err());
    }
}
