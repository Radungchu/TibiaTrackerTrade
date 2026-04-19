use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use crate::state::Profile;
use serde_json;

/// Get the default profiles directory
pub fn get_default_profiles_dir() -> PathBuf {
    let base = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join(".tibia-trade").join("profiles")
}

/// Get the profile file path for a given profile name
pub fn get_profile_path(profile_name: &str, custom_dir: Option<&str>) -> PathBuf {
    let base_dir = if let Some(dir) = custom_dir {
        PathBuf::from(dir).join("profiles")
    } else {
        get_default_profiles_dir()
    };
    
    // Ensure directory exists
    if !base_dir.exists() {
        let _ = fs::create_dir_all(&base_dir);
    }
    
    base_dir.join(format!("{}.json", profile_name))
}

/// Load a profile from disk
pub fn load_profile(profile_name: &str, custom_dir: Option<&str>) -> Result<Profile, String> {
    let path = get_profile_path(profile_name, custom_dir);
    
    if !path.exists() {
        return Err(format!("Profile '{}' not found", profile_name));
    }
    
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read profile: {}", e))?;
    
    serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse profile: {}", e))
}

/// Save a profile atomically (write to temp, then rename)
pub fn save_profile(profile: &Profile, custom_dir: Option<&str>) -> Result<(), String> {
    let path = get_profile_path(&profile.name, custom_dir);
    
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }
    
    // Serialize to JSON with pretty printing
    let content = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Failed to serialize profile: {}", e))?;
    
    // Write to temporary file first (atomic save pattern)
    let temp_path = path.with_extension("json.tmp");
    let mut file = fs::File::create(&temp_path)
        .map_err(|e| format!("Failed to create temp file: {}", e))?;
    
    file.write_all(content.as_bytes())
        .map_err(|e| format!("Failed to write temp file: {}", e))?;
    
    // Flush and sync to ensure data is written
    file.sync_all()
        .map_err(|e| format!("Failed to sync temp file: {}", e))?;
    drop(file);
    
    // Rename temp file to actual file (atomic on most filesystems)
    fs::rename(&temp_path, &path)
        .map_err(|e| format!("Failed to finalize save: {}", e))?;
    
    Ok(())
}

/// List all available profiles
pub fn list_profiles(custom_dir: Option<&str>) -> Result<Vec<String>, String> {
    let base_dir = if let Some(dir) = custom_dir {
        PathBuf::from(dir).join("profiles")
    } else {
        get_default_profiles_dir()
    };
    
    if !base_dir.exists() {
        return Ok(Vec::new());
    }
    
    let mut profiles = Vec::new();
    
    let entries = fs::read_dir(&base_dir)
        .map_err(|e| format!("Failed to read profiles directory: {}", e))?;
    
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                profiles.push(stem.to_string());
            }
        }
    }
    
    Ok(profiles)
}

/// Delete a profile
pub fn delete_profile(profile_name: &str, custom_dir: Option<&str>) -> Result<(), String> {
    let path = get_profile_path(profile_name, custom_dir);
    
    if !path.exists() {
        return Err(format!("Profile '{}' not found", profile_name));
    }
    
    fs::remove_file(&path)
        .map_err(|e| format!("Failed to delete profile: {}", e))?;
    
    Ok(())
}

/// Set a custom save directory
pub fn set_save_directory(path: &str) -> Result<(), String> {
    let dir = PathBuf::from(path);
    
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }
    
    // Create profiles subdirectory
    let profiles_dir = dir.join("profiles");
    fs::create_dir_all(&profiles_dir)
        .map_err(|e| format!("Failed to create profiles directory: {}", e))?;
    
    Ok(())
}

/// Export all data to a backup JSON file
pub fn export_backup(profile: &Profile, dest_path: &str) -> Result<(), String> {
    let content = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Failed to serialize profile: {}", e))?;
    
    fs::write(dest_path, content)
        .map_err(|e| format!("Failed to write backup file: {}", e))?;
    
    Ok(())
}

/// Import data from a backup JSON file
pub fn import_backup(source_path: &str) -> Result<Profile, String> {
    let content = fs::read_to_string(source_path)
        .map_err(|e| format!("Failed to read backup file: {}", e))?;
    
    serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse backup file: {}", e))
}
