use std::sync::{Arc, Mutex};

use rusqlite::Connection;

#[derive(Clone)]
pub struct Db(Arc<Mutex<Connection>>);

mod accounts;
mod banners;
mod cache;
mod content;
mod core;
mod datapacks;
mod groups;
mod instances;
mod migrations;
mod models;
mod operations;
mod runs;
mod server_content;
mod servers;
mod settings;
mod skins;
mod stats;

pub use datapacks::DatapackRecord;
pub use models::{
    ActiveRun, ActiveServerRun, BannerRecord, CachedResponse, ContentFile, ContentUpdate,
    DayBucket, ExternalInstanceLink, InstanceGroup, InstanceOrganization, InstancePlacement,
    InstancePlayStat, InstanceTag, InstanceTagging, LoaderPlayStat, PendingOperation, PlaySession,
    PlayStats, SkinRecord,
};

use migrations::{migrate, SCHEMA_VERSION};

#[cfg(test)]
mod update_inventory_tests {
    use super::{ContentUpdate, Db};
    use crate::search::updates::{read_instance_update_inventory, KINDS};

    #[test]
    fn inventory_read_failure_keeps_last_good_updates_and_retry_recovers() {
        let db = Db::open_in_memory().unwrap();
        let instance = "fixture-instance";
        let last_good = ContentUpdate {
            kind: "resourcepacks".into(),
            file_name: "old.zip".into(),
            latest_version_id: "known-version".into(),
            latest_name: "Known update".into(),
            latest_file_name: "new.zip".into(),
        };
        db.replace_content_updates(instance, &[last_good], 123)
            .unwrap();

        // The first content kind is readable. A malformed SQLite field in the
        // second kind must not be treated as an empty inventory.
        db.0
            .lock()
            .unwrap()
            .execute_batch(
                "INSERT INTO content_files (instance_id, kind, file_name, title)
                     VALUES ('fixture-instance', 'mods', 'valid.jar', 'Valid'),
                            ('fixture-instance', 'resourcepacks', 'old.zip', X'FF');",
            )
            .unwrap();
        assert!(db.content_files(instance, "mods").is_ok());
        assert!(db.content_files(instance, "resourcepacks").is_err());
        assert!(read_instance_update_inventory(&db, instance).is_err());
        let retained = db.content_updates(instance).unwrap();
        assert_eq!(retained.len(), 1);
        assert_eq!(retained[0].latest_version_id, "known-version");
        assert_eq!(db.updates_checked_at(instance).unwrap(), Some(123));

        db.0
            .lock()
            .unwrap()
            .execute_batch(
                "UPDATE content_files SET title = 'Recovered'
                 WHERE instance_id = 'fixture-instance' AND kind = 'resourcepacks';",
            )
            .unwrap();
        let (_, inventory) = read_instance_update_inventory(&db, instance).unwrap();
        assert_eq!(inventory.len(), KINDS.len());
        assert_eq!(inventory[0].1[0].file_name, "valid.jar");
        assert_eq!(inventory[1].1[0].file_name, "old.zip");
        assert!(inventory[2].1.is_empty());
        assert_eq!(db.updates_checked_at(instance).unwrap(), Some(123));
    }

    #[test]
    fn unreadable_pack_update_setting_is_not_treated_as_disabled() {
        let db = Db::open_in_memory().unwrap();
        db.0
            .lock()
            .unwrap()
            .execute_batch(
                "INSERT INTO settings(key, value) VALUES('launcher', 'invalid json');",
            )
            .unwrap();
        assert!(read_instance_update_inventory(&db, "fixture-instance").is_err());
    }
}
