
use base::config::keys;
use hbb_common::config;

pub(crate) fn apply_defaults() {
    // Application identity
    *config::APP_NAME.write().unwrap() =
        "IniciativaTI".to_owned();

    // Server and connection defaults
    {
        let mut settings =
            config::DEFAULT_SETTINGS.write().unwrap();

        settings.insert(
            keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(),
            "187.77.241.196:21116".to_owned(),
        );

        settings.insert(
            keys::OPTION_RELAY_SERVER.to_owned(),
            "187.77.241.196:21117".to_owned(),
        );

        settings.insert(
            keys::OPTION_KEY.to_owned(),
            "yAW1JHJIFlTZMq9D2HGrF2S3XBjGTFAXHrKXQHAutmU=".to_owned(),
        );

        settings.insert(
            keys::OPTION_ALLOW_REMOVE_WALLPAPER.to_owned(),
            "Y".to_owned(),
        );

        settings.insert(
            keys::OPTION_ENABLE_ABR.to_owned(),
            "Y".to_owned(),
        );

        settings.insert(
            keys::OPTION_ENABLE_HWCODEC.to_owned(),
            "Y".to_owned(),
        );

        settings.insert(
            keys::OPTION_ENABLE_FILE_TRANSFER.to_owned(),
            "Y".to_owned(),
        );

        settings.insert(
            keys::OPTION_ENABLE_CLIPBOARD.to_owned(),
            "Y".to_owned(),
        );
    }

    // Remote session display defaults
    {
        let mut settings =
            config::DEFAULT_DISPLAY_SETTINGS.write().unwrap();

        settings.insert(
            keys::OPTION_SHOW_REMOTE_CURSOR.to_owned(),
            "Y".to_owned(),
        );

        settings.insert(
            keys::OPTION_IMAGE_QUALITY.to_owned(),
            "balanced".to_owned(),
        );

        settings.insert(
            keys::OPTION_DISABLE_CLIPBOARD.to_owned(),
            "N".to_owned(),
        );
    }

    // Local application preferences
    {
        let mut settings =
            config::DEFAULT_LOCAL_SETTINGS.write().unwrap();

        settings.insert(
            keys::OPTION_ENABLE_OPEN_NEW_CONNECTIONS_IN_TABS.to_owned(),
            "Y".to_owned(),
        );

        settings.insert(
            keys::OPTION_THEME.to_owned(),
            "dark".to_owned(),
        );

        settings.insert(
            keys::OPTION_LANGUAGE.to_owned(),
            "pt-br".to_owned(),
        );
    }

    // Keep the tray icon visible
    {
        let mut settings =
            config::BUILTIN_SETTINGS.write().unwrap();

        settings.insert(
            keys::OPTION_HIDE_TRAY.to_owned(),
            "N".to_owned(),
        );
    }
}
