use sigmaos_debsums::{
    excluded_by_dpkg, fnmatch, is_package_operand, parse_args, parse_conffiles, parse_md5sums,
    parse_replaces,
};
use std::collections::HashSet;

#[test]
fn parse_md5sums_extracts_valid_entries() {
    // Arrange
    let text = "d41d8cd98f00b204e9800998ecf8427e  usr/bin/tool\n\
                not-a-sum line\n\
                0123456789abcdef0123456789abcdef  ./etc/conf\n";

    // Act
    let entries = parse_md5sums(text);

    // Assert
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].sum, "d41d8cd98f00b204e9800998ecf8427e");
    assert_eq!(entries[0].path, "usr/bin/tool");
    assert_eq!(entries[1].path, "etc/conf");
}

#[test]
fn fnmatch_star_and_question() {
    // Arrange/Act/Assert: flags=0 — wildcards match '/'.
    assert!(fnmatch("/usr/lib/*", "/usr/lib/a/b.so"));
    assert!(fnmatch("/etc/*.conf", "/etc/x.conf"));
    assert!(!fnmatch("/etc/*.conf", "/etc/x.conf.bak"));
    assert!(fnmatch("/a?c", "/abc"));
    assert!(!fnmatch("/a?c", "/ac"));
}

#[test]
fn parse_conffiles_skips_markers() {
    // Arrange
    let text = " /etc/keep.conf abc123\n /etc/old.conf def456 obsolete\n\
                /etc/gone.conf 999 remove-on-upgrade\n badline\n";

    // Act
    let map = parse_conffiles(text, false);

    // Assert
    assert_eq!(map.len(), 2);
    assert_eq!(map.get("etc/keep.conf").unwrap(), "abc123");
    assert!(map.contains_key("etc/old.conf"));
    assert!(!map.contains_key("etc/gone.conf"));

    // Act: ignore_obsolete drops obsolete entries.
    let map2 = parse_conffiles(text, true);
    assert!(!map2.contains_key("etc/old.conf"));
}

#[test]
fn parse_replaces_handles_versions() {
    // Arrange/Act
    let pairs = parse_replaces("foo (<< 2.0), bar, baz (= 1.0)");

    // Assert
    assert_eq!(pairs.len(), 3);
    assert_eq!(pairs[0], ("foo".to_string(), "<< 2.0".to_string()));
    assert_eq!(pairs[1], ("bar".to_string(), "all".to_string()));
    assert_eq!(pairs[2].0, "baz");
}

#[test]
fn package_operand_classification() {
    // Arrange/Act/Assert
    assert!(is_package_operand("bash"));
    assert!(is_package_operand("libc6:amd64"));
    assert!(is_package_operand("foo+bar-1.0"));
    assert!(!is_package_operand("/tmp/x.deb"));
    assert!(!is_package_operand("pkg_name"));
    assert!(!is_package_operand("pkg.deb"));
}

#[test]
fn parse_args_flags_and_operands() {
    // Arrange/Act
    let opts = parse_args(&[
        "-a".into(),
        "--report-mismatches".into(),
        "mypkg".into(),
        "/tmp/x.deb".into(),
    ])
    .unwrap();

    // Assert
    assert!(opts.all);
    assert!(opts.report_mismatches);
    assert_eq!(
        opts.args,
        vec!["mypkg".to_string(), "/tmp/x.deb".to_string()]
    );
}

#[test]
fn parse_args_rejects_unknown_option() {
    // Arrange/Act
    let res = parse_args(&["--bogus".to_string()]);

    // Assert
    assert!(res.is_err());
}

#[test]
fn excluded_by_dpkg_last_match_wins() {
    // Arrange
    let rules = vec![
        (true, "/usr/share/doc/*".to_string()),
        (false, "/usr/share/doc/pkg/*".to_string()),
    ];

    // Act/Assert
    assert!(excluded_by_dpkg(&rules, "/usr/share/doc/other"));
    assert!(!excluded_by_dpkg(&rules, "/usr/share/doc/pkg/readme"));
}

#[test]
fn localepurge_detection() {
    // Arrange
    let mut locales = HashSet::new();
    locales.insert("fr".to_string());

    // Act/Assert: fr is nopurged → not a purge candidate; de is → true.
    // Paths are root-relative without a leading slash.
    assert!(!sigmaos_debsums::is_localepurge_file(
        "usr/share/locale/fr/LC_MESSAGES/x.mo",
        &locales
    ));
    assert!(sigmaos_debsums::is_localepurge_file(
        "usr/share/locale/de/LC_MESSAGES/x.mo",
        &locales
    ));
}
