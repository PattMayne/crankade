use crate::utils::{ Link };

pub struct AndroidAppData {
    pub title: String,
    pub description: String,
    pub download_links: Vec<Link>,
    pub image_filename: String,
    pub privay_url: String
}

/**
 * We won't have any links until we publish the games.
 */
pub fn get_android_apps_data() -> Vec<AndroidAppData> {

    // CRANKWORD DATA

    let crankword_links: Vec<Link> = vec![
        Link {
            url: "#".to_string(),
            title: "COMING SOON!".to_string(),
        },
    ];

    let crankword_privacy_url: String = "/static/crankword_privacy_policy.html".to_string();

    let _crankword_data: AndroidAppData = AndroidAppData {
        title: "Crankword".to_string(),
        description: "A word-guessing game.".to_string(),
        download_links: crankword_links,
        image_filename: "crankword_icon.png".to_string(),
        privay_url: crankword_privacy_url,
    };


    // CRIBBAGE MATRIX DATA


    let cribbage_matrix_links: Vec<Link> = vec![
        Link {
            url: "https://play.google.com/store/apps/details?id=com.crankade.cribbagematrix".to_string(),
            title: "Google Play".to_string(),
        },
    ];

    let cribbage_matrix_privacy_url: String = "/static/cribbage_matrix_privacy_policy.html".to_string();

    let cribbage_matrix_data: AndroidAppData = AndroidAppData {
        title: "Cribbage Matrix".to_string(),
        description: "Use Cribbage rules to score points with combinations on the board.It's like Cribbage meets Scrabble! <br>QA credits: Harry Stenson".to_string(),
        download_links: cribbage_matrix_links,
        image_filename: "cribbage_matrix_icon.png".to_string(),
        privay_url: cribbage_matrix_privacy_url,
    };


    // CRIBBETRIS MATRIX DATA


    let cribbetris_links: Vec<Link> = vec![
        Link {
            url: "https://play.google.com/store/apps/details?id=com.crankade.cribbetris".to_string(),
            title: "Google Play".to_string(),
        },
    ];

    let cribbetris_privacy_url: String = "/static/cribbetris_privacy_policy.html".to_string();

    let cribbetris_data: AndroidAppData = AndroidAppData {
        title: "Cribbetris".to_string(),
        description: "Cribbage meets Tetris!".to_string(),
        download_links: cribbetris_links,
        image_filename: "cribbetris_icon.png".to_string(),
        privay_url: cribbetris_privacy_url,
    };

    vec![
        cribbage_matrix_data,
        cribbetris_data
    ]


}