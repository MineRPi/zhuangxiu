use reqwest::Client as HttpClient;
use serde::Deserialize;

use crate::config::Config;
use crate::error::AppError;

/// Response from the WeChat Mini Program code2session API.
#[derive(Debug, Deserialize)]
pub struct Code2SessionResponse {
    pub openid: Option<String>,
    pub session_key: Option<String>,
    pub errcode: Option<i64>,
    pub errmsg: Option<String>,
}

/// Exchange a WeChat Mini Program login code for the user's openid.
///
/// Calls `https://api.weixin.qq.com/sns/jscode2session` with the configured
/// app credentials.  Returns the parsed response, or an `AppError::WechatApi`
/// if the HTTP request itself fails or WeChat returns an error code.
pub async fn code2session(config: &Config, code: &str) -> Result<Code2SessionResponse, AppError> {
    let url = format!(
        "https://api.weixin.qq.com/sns/jscode2session?appid={}&secret={}&js_code={}&grant_type=authorization_code",
        config.wechat_app_id, config.wechat_app_secret, code
    );

    let resp = HttpClient::new()
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::WechatApi(format!("HTTP request failed: {}", e)))?
        .json::<Code2SessionResponse>()
        .await
        .map_err(|e| AppError::WechatApi(format!("Failed to parse WeChat response: {}", e)))?;

    // If WeChat returned an error code and no openid, treat as failure.
    if resp.openid.is_none() && resp.errcode.is_some() {
        return Err(AppError::WechatApi(format!(
            "WeChat errcode: {} msg: {}",
            resp.errcode.unwrap_or(0),
            resp.errmsg.as_deref().unwrap_or("unknown")
        )));
    }

    Ok(resp)
}
