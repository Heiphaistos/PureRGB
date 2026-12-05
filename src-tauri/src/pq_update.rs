//! Couche post-quantique de la mise à jour (modèle commun, copié dans chaque appli Tauri).
//!
//! Le plugin Tauri vérifie l'installeur avec minisign (Ed25519). On ajoute une SECONDE signature, ML-DSA-65 (FIPS 204) :
//! `latest.json` porte un champ `pq_signature` = signature ML-DSA du message canonique ci-dessous (version, et pour chaque
//! plateforme : url + signature minisign de l'installeur). Une mise à jour n'est acceptée que si les DEUX tiennent : un
//! ordinateur quantique qui casserait Ed25519 ne peut pas forger de mise à jour (il changerait la signature minisign du
//! manifeste, donc invaliderait la signature ML-DSA). Signature faite en CI (scripts/sign-update-pq.mjs).
use base64::Engine;
use fips204::ml_dsa_65;
use fips204::traits::{SerDes, Verifier};
use serde_json::Value;

/// Clé publique ML-DSA-65 de cette appli (base64). La clé privée est le secret CI `UPDATE_SIGNING_KEY_PQ`.
const PUBLIC_KEY_B64: &str = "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";
/// Séparation de domaine : une signature d'une autre appli ou d'un autre usage ne passe pas.
const DOMAIN: &str = "forge update pq1|purergb\n";

/// Message canonique signé : identique à scripts/sign-update-pq.mjs.
pub fn canonical_message(manifest: &Value) -> Option<String> {
    let version = manifest.get("version")?.as_str()?;
    let mut lines: Vec<String> = Vec::new();
    for (platform, entry) in manifest.get("platforms")?.as_object()? {
        lines.push(format!("{platform}|{}|{}", entry.get("url")?.as_str()?, entry.get("signature")?.as_str()?));
    }
    if lines.is_empty() {
        return None;
    }
    lines.sort();
    Some(format!("{DOMAIN}version:{version}\n{}\n", lines.join("\n")))
}

fn verify_with(public_key_b64: &str, message: &[u8], signature_b64: &str) -> Result<(), String> {
    let b64 = base64::engine::general_purpose::STANDARD;
    let pk_bytes: [u8; ml_dsa_65::PK_LEN] = b64
        .decode(public_key_b64.trim())
        .map_err(|_| "clé publique post-quantique illisible".to_string())?
        .try_into()
        .map_err(|_| "clé publique post-quantique de mauvaise taille".to_string())?;
    let sig: [u8; ml_dsa_65::SIG_LEN] = b64
        .decode(signature_b64.trim())
        .map_err(|_| "signature post-quantique illisible".to_string())?
        .try_into()
        .map_err(|_| "signature post-quantique de mauvaise taille".to_string())?;
    let pk = ml_dsa_65::PublicKey::try_from_bytes(pk_bytes).map_err(|_| "clé publique post-quantique invalide".to_string())?;
    if pk.verify(message, &sig, &[]) { Ok(()) } else { Err("signature post-quantique invalide".to_string()) }
}

/// Vérifie le manifeste de mise à jour (tel que le plugin l'a reçu : `update.rawJson`) avec la clé embarquée.
pub fn verify_manifest(manifest: &Value) -> Result<(), String> {
    verify_manifest_with(PUBLIC_KEY_B64, manifest)
}

fn verify_manifest_with(public_key_b64: &str, manifest: &Value) -> Result<(), String> {
    let sig = manifest.get("pq_signature").and_then(Value::as_str).ok_or("signature post-quantique absente : mise à jour refusée")?;
    let message = canonical_message(manifest).ok_or("manifeste de mise à jour incomplet")?;
    verify_with(public_key_b64, message.as_bytes(), sig)
}

/// Vérifie un fichier isolé (ex. exe portable) : la signature couvre `DOMAIN + nom + SHA-256` (hex minuscule).
pub fn verify_file(name: &str, sha256_hex: &str, signature_b64: &str) -> Result<(), String> {
    let message = format!("{DOMAIN}file:{name}\nsha256:{}\n", sha256_hex.to_ascii_lowercase());
    verify_with(PUBLIC_KEY_B64, message.as_bytes(), signature_b64)
}

/// Commande Tauri : à appeler depuis le front AVANT de proposer ou de télécharger la mise à jour.
#[tauri::command]
pub fn update_verify_pq(raw: Value) -> Result<(), String> {
    verify_manifest(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fips204::traits::Signer;
    use serde_json::json;

    fn signed(manifest: &mut Value) -> String {
        let (pk, sk) = ml_dsa_65::try_keygen().unwrap();
        let msg = canonical_message(manifest).unwrap();
        let sig = sk.try_sign(msg.as_bytes(), &[]).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD;
        manifest["pq_signature"] = json!(b64.encode(sig));
        b64.encode(pk.into_bytes())
    }

    fn sample() -> Value {
        json!({ "version": "1.2.3", "notes": "x", "platforms": {
            "windows-x86_64": { "url": "https://example.test/a.exe", "signature": "SIGA" },
            "linux-x86_64": { "url": "https://example.test/a.AppImage", "signature": "SIGB" } } })
    }

    #[test]
    fn accepts_a_signed_manifest_and_ignores_extra_fields() {
        let mut m = sample();
        let pk = signed(&mut m);
        m["notes"] = json!("changed notes are not covered");
        assert!(verify_manifest_with(&pk, &m).is_ok());
    }

    #[test]
    fn refuses_tampering() {
        let mut m = sample();
        let pk = signed(&mut m);
        for edit in [
            |v: &mut Value| v["version"] = json!("9.9.9"),
            |v: &mut Value| v["platforms"]["windows-x86_64"]["url"] = json!("https://evil.test/a.exe"),
            |v: &mut Value| v["platforms"]["windows-x86_64"]["signature"] = json!("EVIL"),
            |v: &mut Value| { v["platforms"]["mac"] = json!({"url": "u", "signature": "s"}); },
        ] {
            let mut t = m.clone();
            edit(&mut t);
            assert!(verify_manifest_with(&pk, &t).is_err());
        }
    }

    #[test]
    fn refuses_missing_wrong_or_garbage_signature() {
        let mut m = sample();
        let pk = signed(&mut m);
        let mut none = m.clone();
        none.as_object_mut().unwrap().remove("pq_signature");
        assert!(verify_manifest_with(&pk, &none).is_err());
        let mut junk = m.clone();
        junk["pq_signature"] = json!("not base64 !!");
        assert!(verify_manifest_with(&pk, &junk).is_err());
        let mut other = sample();
        let other_pk = signed(&mut other);
        assert!(verify_manifest_with(&other_pk, &m).is_err(), "signature d'une autre clé");
    }

    #[test]
    fn shipped_key_rejects_a_test_signature() {
        let mut m = sample();
        signed(&mut m);
        assert!(verify_manifest(&m).is_err());
    }
}
