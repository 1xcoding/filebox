use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_human_readable() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2.0 KB");
        assert_eq!(format_size(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn invalid_names_are_rejected() {
        assert!(validate_name("   ").is_err());
        assert!(validate_name("..").is_err());
        assert!(validate_name("a/b").is_err());
        assert_eq!(validate_name(" report.txt "), Ok("report.txt".to_string()));
    }

    #[test]
    fn utc_date_conversion_matches_known_dates() {
        let epoch = UNIX_EPOCH;
        assert!(format_utc(epoch).starts_with("1970-01-01 00:00:00"));
        let day = UNIX_EPOCH + std::time::Duration::from_secs(86_400);
        assert!(format_utc(day).starts_with("1970-01-02 00:00:00"));
    }

    fn temp_root(name: &str) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "filebox_test_{}_{}_{}",
            std::process::id(),
            name,
            number
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn copying_resolves_conflicts() {
        let root = temp_root("copy");
        let source = root.join("source.txt");
        let destination = root.join("dest");
        fs::create_dir(&destination).unwrap();
        fs::write(&source, b"payload").unwrap();
        fs::write(destination.join("source.txt"), b"old").unwrap();

        let first = copy_path(&source, &destination.join("source.txt"), ConflictMode::Rename)
            .unwrap();
        assert_eq!(first.copied, 1);
        assert_eq!(
            fs::read_to_string(destination.join("source (2).txt")).unwrap(),
            "payload"
        );

        let second =
            copy_path(&source, &destination.join("source.txt"), ConflictMode::Replace).unwrap();
        assert_eq!(second.copied, 1);
        assert_eq!(
            fs::read_to_string(destination.join("source.txt")).unwrap(),
            "payload"
        );

        let skipped =
            copy_path(&source, &destination.join("source.txt"), ConflictMode::Skip).unwrap();
        assert_eq!(skipped.copied, 0);
        assert!(copy_path(&root, &root.join("inside"), ConflictMode::Replace).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn moving_and_deleting_work_recursively() {
        let root = temp_root("move");
        let source = root.join("tree");
        let nested = source.join("nested");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("a.txt"), b"12345").unwrap();
        let target = root.join("moved");

        move_path(&source, &target, ConflictMode::Replace).unwrap();
        assert!(!source.exists());
        assert_eq!(folder_stats(&target).unwrap(), (5, 2));

        let (deleted, errors) = delete_paths(&[target.clone()]);
        assert_eq!(deleted, 1);
        assert!(errors.is_empty());
        assert!(!target.exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
