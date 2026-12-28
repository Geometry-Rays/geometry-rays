use rand::seq::IndexedRandom;

// This is the function for parsing the level download response from the servers
pub fn parse_level_download_response(
    level_download_result: String,
    online_level_name: &mut String,
    online_level_desc: &mut String,
    online_level_diff: &mut u8,
    online_level_rated: &mut bool,
    online_level_creator: &mut String,
    online_level_downloads: &mut String,
    online_level_likes: &mut String,
    online_level_dislikes: &mut String,
    online_level_data: &mut String
) {
    let level_download_result_parts: Vec<&str> = level_download_result.split(";;;;;").collect();
    let level_download_result_parts_empty_user: Vec<&str> = level_download_result.split(";;;;;;").collect();
    let name_desc: Vec<&str> = level_download_result_parts[0].split(";").collect();

    *online_level_name = name_desc[0].to_string();
    *online_level_desc = name_desc[1].to_string();
    *online_level_diff = name_desc[2].parse().unwrap();
    *online_level_downloads = name_desc[5].to_string();
    *online_level_likes = name_desc[6].to_string();
    *online_level_dislikes = name_desc[7].to_string();
    if name_desc.len() > 4 {
        *online_level_creator = name_desc[4].parse().unwrap();
    } else {
        *online_level_creator = "".to_string();
    }

    if name_desc.len() > 4 {
        *online_level_data = level_download_result_parts[1].to_string();
    } else {
        *online_level_data = level_download_result_parts_empty_user[1].to_string();
    }

    if name_desc[3] == "0" {
        *online_level_rated = false
    } else {
        *online_level_rated = true
    }
}

pub fn parse_splash_text_list(
    splash_text_list: String,
    splash_text: &mut String,
    splash_text_color: &mut String,
    splash_text_size: &mut u8,
    splash_text_extra: &mut String
) {
    let splash_text_vec: Vec<&str> = splash_text_list.split(";").collect();
    let mut splash_text_item: String = String::new();

    if let Some(x) = splash_text_vec.choose(&mut rand::rng()) { splash_text_item = x.to_string() }

    let splash_text_values: Vec<&str> = splash_text_item.split(":").collect();

    *splash_text = splash_text_values[0].to_string();
    *splash_text_color = splash_text_values[1].to_string();
    *splash_text_size = splash_text_values[2].parse().unwrap();
    *splash_text_extra = splash_text_values[3].to_string();
}