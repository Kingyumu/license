use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::Local;
use rand::Rng;
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs1v15::Pkcs1v15Sign;
use rsa::RsaPrivateKey;
use sha1::{Digest, Sha1};

use crate::domain::LicensePart;
use crate::resources::{CA_CRT, CA_KEY, PRODUCT_CODES_TXT};

/// 许可证处理器
pub struct LicenseHandler;

impl LicenseHandler {
    /// 构建激活证书
    ///
    /// 返回格式: {licenseId}-{base64(json)}-{base64(signature)}-{base64(cert_DER)}
    pub fn build(licensee_name: &str, assignee_name: &str, year: i32, extra_codes: &[String]) -> Result<String, String> {
        // 解析 CA 证书 (PEM → DER)
        let cert_der = Self::pem_to_der(CA_CRT)
            .map_err(|e| format!("Failed to parse CA cert: {}", e))?;

        // 解析 CA 私钥
        let private_key = RsaPrivateKey::from_pkcs1_pem(
            &String::from_utf8_lossy(CA_KEY),
        )
        .map_err(|e| format!("Failed to parse CA key: {}", e))?;

        // 计算过期日期
        let date = (Local::now() + chrono::Duration::days(year as i64 * 365))
            .format("%Y-%m-%d")
            .to_string();

        // 生成随机 licenseId (15位大写字母)
        let license_id = Self::random_upper(15);

        // 处理 licenseeName
        let licensee_name = if licensee_name.is_empty() {
            Self::random_upper(6)
        } else if licensee_name.len() > 15 {
            licensee_name[..15].to_string()
        } else {
            licensee_name.to_string()
        };

        // 处理 assigneeName
        let assignee_name = if assignee_name.is_empty() {
            Self::random_upper(6)
        } else if assignee_name.len() > 15 {
            assignee_name[..15].to_string()
        } else {
            assignee_name.to_string()
        };

        // 获取产品编码
        let mut product_codes = Self::parse_product_codes();
        for code in extra_codes {
            if !code.trim().is_empty() {
                product_codes.insert(code.trim().to_string());
            }
        }

        // 构建 LicensePart
        let license_part = LicensePart::new(
            license_id.clone(),
            licensee_name,
            assignee_name,
            &product_codes.into_iter().collect::<Vec<_>>(),
            &date,
        );

        // JSON → bytes → Base64
        let json_str = license_part.to_json();
        let json_bytes = json_str.as_bytes();
        let json_base64 = BASE64.encode(json_bytes);

        // SHA1withRSA 签名
        let signature = Self::sign(&private_key, json_bytes)
            .map_err(|e| format!("Signing failed: {}", e))?;
        let sig_base64 = BASE64.encode(&signature);

        // 证书 DER → Base64
        let cert_base64 = BASE64.encode(&cert_der);

        Ok(format!("{}-{}-{}-{}", license_id, json_base64, sig_base64, cert_base64))
    }

    /// PEM 解码为 DER 字节
    fn pem_to_der(pem_bytes: &[u8]) -> Result<Vec<u8>, String> {
        let pem_str = String::from_utf8_lossy(pem_bytes);
        let pem = pem::parse(&*pem_str).map_err(|e| format!("PEM parse error: {}", e))?;
        Ok(pem.contents().to_vec())
    }

    /// 使用 RSA 私钥对数据进行 SHA1withRSA (PKCS1v15) 签名
    fn sign(private_key: &RsaPrivateKey, data: &[u8]) -> Result<Vec<u8>, String> {
        let mut hasher = Sha1::new();
        hasher.update(data);
        let hash = hasher.finalize();

        let padding = Pkcs1v15Sign::new::<Sha1>();
        private_key
            .sign(padding, &hash)
            .map_err(|e| format!("RSA sign error: {}", e))
    }

    /// 解析产品编码文件
    fn parse_product_codes() -> std::collections::HashSet<String> {
        PRODUCT_CODES_TXT
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// 生成指定长度的大写随机字符串
    fn random_upper(len: usize) -> String {
        let mut rng = rand::thread_rng();
        (0..len)
            .map(|_| {
                let idx = rng.gen_range(0..26);
                (b'A' + idx) as char
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_license() {
        let result = LicenseHandler::build("TestUser", "TestAssignee", 50, &[]);
        assert!(result.is_ok());
        let license = result.unwrap();
        let parts: Vec<&str> = license.split('-').collect();
        assert_eq!(parts.len(), 4);
        assert_eq!(parts[0].len(), 15); // licenseId
    }
}
