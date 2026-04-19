use reqwest::Client;
use serde_json::{json, Value};
use crate::state::SyncStatus;

/// Google Drive OAuth2 configuration
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_DRIVE_SCOPE: &str = "https://www.googleapis.com/auth/drive.file";

/// Client ID for OAuth2 (replace with your own in production)
const CLIENT_ID: &str = "YOUR_GOOGLE_CLIENT_ID.apps.googleusercontent.com";
const CLIENT_SECRET: &str = "YOUR_GOOGLE_CLIENT_SECRET";
const REDIRECT_URI: &str = "http://localhost:8080/callback";

/// Generate OAuth2 authorization URL for system browser
pub fn get_auth_url() -> String {
    format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent",
        GOOGLE_AUTH_URL,
        CLIENT_ID,
        urlencoding::encode(REDIRECT_URI),
        urlencoding::encode(GOOGLE_DRIVE_SCOPE)
    )
}

/// Exchange authorization code for access and refresh tokens
pub async fn exchange_code_for_token(code: &str) -> Result<TokenResponse, String> {
    let client = Client::new();
    
    let params = [
        ("client_id", CLIENT_ID),
        ("client_secret", CLIENT_SECRET),
        ("code", code),
        ("grant_type", "authorization_code"),
        ("redirect_uri", REDIRECT_URI),
    ];
    
    let response = client
        .post(GOOGLE_TOKEN_URL)
        .form(&params)
        .send()
        .await
        .map_err(|e| format!("Token exchange failed: {}", e))?;
    
    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        return Err(format!("Token exchange failed: {}", text));
    }
    
    let token_response: TokenResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse token response: {}", e))?;
    
    Ok(token_response)
}

/// Refresh an expired access token using the refresh token
pub async fn refresh_access_token(refresh_token: &str) -> Result<TokenResponse, String> {
    let client = Client::new();
    
    let params = [
        ("client_id", CLIENT_ID),
        ("client_secret", CLIENT_SECRET),
        ("refresh_token", refresh_token),
        ("grant_type", "refresh_token"),
    ];
    
    let response = client
        .post(GOOGLE_TOKEN_URL)
        .form(&params)
        .send()
        .await
        .map_err(|e| format!("Token refresh failed: {}", e))?;
    
    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        return Err(format!("Token refresh failed: {}", text));
    }
    
    let token_response: TokenResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse token response: {}", e))?;
    
    Ok(token_response)
}

/// Upload profile data to Google Drive
pub async fn upload_to_drive(
    access_token: &str,
    profile_name: &str,
    content: &str,
    existing_file_id: Option<&str>,
) -> Result<DriveFileResponse, String> {
    let client = Client::new();
    
    let file_metadata = json!({
        "name": format!("tibia-trade-{}.json", profile_name),
        "mimeType": "application/json"
    });
    
    // Create multipart form for file upload
    let boundary = "===============7MA4YWxkTrZu0gW";
    let mut body = String::new();
    
    body.push_str(&format!("--{}\r\n", boundary));
    body.push_str("Content-Type: application/json; charset=UTF-8\r\n\r\n");
    body.push_str(&file_metadata.to_string());
    body.push_str("\r\n");
    
    body.push_str(&format!("--{}\r\n", boundary));
    body.push_str("Content-Type: application/json\r\n\r\n");
    body.push_str(content);
    body.push_str("\r\n");
    
    body.push_str(&format!("--{}--\r\n", boundary));
    
    let url = if let Some(file_id) = existing_file_id {
        format!("https://www.googleapis.com/upload/drive/v3/files/{}?uploadType=multipart", file_id)
    } else {
        "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart".to_string()
    };
    
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", access_token))
        .header("Content-Type", format!("multipart/related; boundary=\"{}\"", boundary))
        .body(body)
        .send()
        .await
        .map_err(|e| format!("Upload failed: {}", e))?;
    
    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        return Err(format!("Upload failed: {}", text));
    }
    
    let file_response: DriveFileResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse upload response: {}", e))?;
    
    Ok(file_response)
}

/// Check if remote file has been modified
pub async fn get_drive_file_info(
    access_token: &str,
    file_name: &str,
) -> Result<Option<DriveFileInfo>, String> {
    let client = Client::new();
    
    let query = format!("name='{}' and trashed=false", file_name);
    
    let response = client
        .get("https://www.googleapis.com/drive/v3/files")
        .query(&[
            ("q", query.as_str()),
            ("fields", "files(id, name, modifiedTime, size)"),
        ])
        .header("Authorization", format!("Bearer {}", access_token))
        .send()
        .await
        .map_err(|e| format!("Failed to query Drive: {}", e))?;
    
    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        return Err(format!("Drive query failed: {}", text));
    }
    
    let result: Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Drive response: {}", e))?;
    
    if let Some(files) = result["files"].as_array() {
        if let Some(file) = files.first() {
            let info = DriveFileInfo {
                id: file["id"].as_str().unwrap_or("").to_string(),
                name: file["name"].as_str().unwrap_or("").to_string(),
                modified_time: file["modifiedTime"].as_str().map(|s| s.to_string()),
                size: file["size"].as_u64().unwrap_or(0),
            };
            return Ok(Some(info));
        }
    }
    
    Ok(None)
}

/// Token response from OAuth2
#[derive(Debug, Clone, serde::Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub expires_in: u64,
    pub refresh_token: Option<String>,
    pub scope: String,
    pub token_type: String,
}

/// File metadata response from Drive API
#[derive(Debug, Clone, serde::Deserialize)]
pub struct DriveFileResponse {
    pub id: String,
    pub name: String,
    pub modified_time: Option<String>,
    pub size: Option<u64>,
}

/// File info for comparison
#[derive(Debug, Clone)]
pub struct DriveFileInfo {
    pub id: String,
    pub name: String,
    pub modified_time: Option<String>,
    pub size: u64,
}

/// Get sync status
pub async fn get_sync_status(
    access_token: Option<&str>,
    profile_name: &str,
) -> SyncStatus {
    if let Some(token) = access_token {
        match get_drive_file_info(token, &format!("tibia-trade-{}.json", profile_name)).await {
            Ok(Some(info)) => {
                return SyncStatus {
                    connected: true,
                    last_sync: info.modified_time,
                    file_id: Some(info.id),
                    file_modified: info.modified_time,
                };
            }
            Ok(None) => {}
            Err(_) => {}
        }
    }
    
    SyncStatus {
        connected: false,
        last_sync: None,
        file_id: None,
        file_modified: None,
    }
}
