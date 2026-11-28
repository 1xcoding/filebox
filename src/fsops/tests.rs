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

#[cfg(test)]
mod merge_and_preview_tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "filebox_merge_test_{}_{}",
            std::process::id(),
            name
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn folders_are_merged_according_to_conflict_mode() {
        let root = temp_root("merge");
        let source = root.join("src");
        let destination = root.join("dst");
        fs::create_dir_all(source.join("sub")).unwrap();
        fs::create_dir_all(&destination).unwrap();
        fs::write(source.join("a.txt"), b"new").unwrap();
        fs::write(source.join("sub").join("b.txt"), b"b").unwrap();
        fs::write(destination.join("a.txt"), b"old").unwrap();
        fs::write(destination.join("keep.txt"), b"keep").unwrap();

        // Merge the source tree into a folder that already has a.txt.
        let merged = copy_path(&source, &destination, ConflictMode::Skip).unwrap();
        assert_eq!(merged.copied, 1);
        assert_eq!(merged.skipped, 1);
        assert_eq!(fs::read_to_string(destination.join("a.txt")).unwrap(), "old");
        assert_eq!(fs::read_to_string(destination.join("sub").join("b.txt")).unwrap(), "b");
        assert_eq!(fs::read_to_string(destination.join("keep.txt")).unwrap(), "keep");

        copy_path(&source, &destination, ConflictMode::Replace).unwrap();
        assert_eq!(fs::read_to_string(destination.join("a.txt")).unwrap(), "new");
        assert_eq!(fs::read_to_string(destination.join("keep.txt")).unwrap(), "keep");

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn preview_drops_incomplete_trailing_character() {
        let root = temp_root("preview");
        let file = root.join("text.txt");
        // Each "é" is two bytes, so a 3-byte limit cuts the third character in half.
        fs::write(&file, "ééé".as_bytes()).unwrap();
        let (text, truncated) = read_text_preview(&file, 3).unwrap();
        assert_eq!(text, "é");
        assert!(truncated);

        let (full, truncated) = read_text_preview(&file, 64).unwrap();
        assert_eq!(full, "ééé");
        assert!(!truncated);

        fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
        assert!(read_text_preview(&file, 64).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
