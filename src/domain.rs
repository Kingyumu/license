use serde::Serialize;

/// 产品信息
#[derive(Serialize)]
pub struct Product {
    pub code: String,
    #[serde(rename = "fallbackDate")]
    pub fallback_date: String,
    #[serde(rename = "paidUpTo")]
    pub paid_up_to: String,
    pub extended: bool,
}

impl Product {
    pub fn new(code: &str, date: &str) -> Self {
        Self {
            code: code.to_string(),
            fallback_date: date.to_string(),
            paid_up_to: date.to_string(),
            extended: true,
        }
    }
}

/// 许可证数据部分
#[derive(Serialize)]
pub struct LicensePart {
    #[serde(rename = "licenseId")]
    pub license_id: String,
    #[serde(rename = "licenseeName")]
    pub licensee_name: String,
    #[serde(rename = "assigneeName")]
    pub assignee_name: String,
    #[serde(rename = "assigneeEmail")]
    pub assignee_email: String,
    #[serde(rename = "licenseRestriction")]
    pub license_restriction: String,
    #[serde(rename = "checkConcurrentUse")]
    pub check_concurrent_use: bool,
    pub products: Vec<Product>,
    pub metadata: String,
    pub hash: String,
    #[serde(rename = "gracePeriodDays")]
    pub grace_period_days: i32,
    #[serde(rename = "isAutoProlongated")]
    pub is_auto_prolongated: bool,
}

impl LicensePart {
    pub fn new(
        license_id: String,
        licensee_name: String,
        assignee_name: String,
        codes: &[String],
        date: &str,
    ) -> Self {
        let products = codes
            .iter()
            .map(|code| Product::new(code, date))
            .collect();

        Self {
            license_id,
            licensee_name,
            assignee_name,
            assignee_email: String::new(),
            license_restriction: String::new(),
            check_concurrent_use: false,
            products,
            metadata: "0120230914PSAX000005".to_string(),
            hash: "TRIAL:-1920204289".to_string(),
            grace_period_days: 7,
            is_auto_prolongated: true,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}
