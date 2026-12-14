use crate::config::Config;
use crate::panel::{excluded_card, panel_json, DocCache};

    #[test]
    fn panel_json_validates() {
        for config in [
            Config::default(),
            Config {
                combat_collapsed: true,
                ..Config::default()
            },
            Config {
                visuals_collapsed: true,
                misc_collapsed: true,
                config_collapsed: true,
                ..Config::default()
            },
            Config {
                excluded: vec!["Steve".into(), "Alex".into(), "Herobrine".into(), "Notch".into()],
                ..Config::default()
            },
        ] {
            let json = panel_json(&config, &mut DocCache::default());
            let panel: ui::mod_panel::Panel =
                serde_json::from_str(&json).expect("panel JSON parses");
            panel.validate().expect("panel validates");
        }
    }

    #[test]
    fn dump_excluded_card() {
        let config = Config {
            excluded: vec!["Steve".into(), "Alex".into()],
            ..Config::default()
        };
        let card = excluded_card(&config);
        serde_json::from_str::<serde_json::Value>(&card)
            .unwrap_or_else(|e| panic!("card JSON invalid: {e}"));
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/card_dump.json"),
            card,
        )
        .unwrap();
    }

    #[test]
    fn dump_panel_json() {
        let config = Config {
            excluded: vec!["Steve".into(), "Alex".into(), "Herobrine".into(), "Notch".into()],
            ..Config::default()
        };
        std::fs::write(
            concat!(env!("CARGO_MANIFEST_DIR"), "/panel_dump.json"),
            panel_json(&config, &mut DocCache::default()),
        )
        .unwrap();
    }
