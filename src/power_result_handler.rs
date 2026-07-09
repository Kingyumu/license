use num_bigint::{BigInt, Sign};
use rsa::pkcs1::DecodeRsaPublicKey;
use rsa::traits::PublicKeyParts;
use rsa::RsaPublicKey;
use x509_cert::Certificate;
use der::Decode;

use crate::resources::{CA_CRT, ROOT_CRT};

/// Power.conf 结果处理器
pub struct PowerResultHandler;

impl PowerResultHandler {
    /// 构建 power.conf 的 Result 行
    ///
    /// 格式: EQUAL,{x},{y},{z}->{r}
    /// - x: CA 证书的签名密文
    /// - y: 固定 65537
    /// - z: 根证书的 RSA 公钥模数
    /// - r: x^(CA公钥指数) mod (CA公钥模数)
    pub fn build() -> Result<String, String> {
        // 解析 CA 证书
        let ca_pem = pem::parse(CA_CRT).map_err(|e| format!("CA cert parse error: {}", e))?;
        let ca_cert = Certificate::from_der(ca_pem.contents())
            .map_err(|e| format!("CA cert DER parse error: {}", e))?;

        // 解析根证书
        let root_pem = pem::parse(ROOT_CRT).map_err(|e| format!("Root cert parse error: {}", e))?;
        let root_cert = Certificate::from_der(root_pem.contents())
            .map_err(|e| format!("Root cert DER parse error: {}", e))?;

        // x: CA 证书的签名 (BitString 字段)
        let sig_bytes = ca_cert.signature.raw_bytes();
        let x = BigInt::from_bytes_be(Sign::Plus, sig_bytes);

        // y: 固定指数 65537
        let y = BigInt::from(65537i32);

        // 从根证书提取公钥模数
        let root_pub_key = Self::extract_rsa_public_key(&root_cert)?;
        let z = BigInt::from_bytes_be(Sign::Plus, &root_pub_key.n().to_bytes_be());

        // 从 CA 证书提取公钥
        let ca_pub_key = Self::extract_rsa_public_key(&ca_cert)?;
        let ca_n = BigInt::from_bytes_be(Sign::Plus, &ca_pub_key.n().to_bytes_be());
        let ca_e = BigInt::from_bytes_be(Sign::Plus, &ca_pub_key.e().to_bytes_be());

        // r = x^e mod n (使用 CA 证书的公钥)
        let r = x.modpow(&ca_e, &ca_n);

        Ok(format!("EQUAL,{},{},{}->{}", x, y, z, r))
    }

    /// 从 X.509 证书中提取 RSA 公钥
    fn extract_rsa_public_key(cert: &Certificate) -> Result<RsaPublicKey, String> {
        let spki = &cert.tbs_certificate.subject_public_key_info;
        let pk_bytes = spki.subject_public_key.raw_bytes();

        RsaPublicKey::from_pkcs1_der(pk_bytes)
            .map_err(|e| format!("RSA public key parse error: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_power_result() {
        let result = PowerResultHandler::build();
        assert!(result.is_ok());
        let s = result.unwrap();
        assert!(s.starts_with("EQUAL,"));
        assert!(s.contains("->"));
    }
}
