/// 嵌入式资源文件
pub const CA_CRT: &[u8] = include_bytes!("../resources/ca.crt");
pub const CA_KEY: &[u8] = include_bytes!("../resources/ca.key");
pub const ROOT_CRT: &[u8] = include_bytes!("../resources/root.crt");
pub const PRODUCT_CODES_TXT: &str = include_str!("../resources/product_codes.txt");
pub const JETBRA_ZIP: &[u8] = include_bytes!("../resources/jetbra.zip");
