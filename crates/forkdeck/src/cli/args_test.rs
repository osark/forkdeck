use super::*;

fn flags(args: &[&str]) -> Result<OpenFlags, String> {
    open_flags(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

#[test]
fn takes_the_go_flag_forms() {
    for args in [
        &["-input", "x", "-json"][..],
        &["--input", "x", "--json"],
        &["--input=x", "-json=true"],
        &["-input=x", "--json=1", "--"],
    ] {
        let got = flags(args).unwrap();
        assert_eq!((got.input.as_str(), got.json), ("x", true), "{args:?}");
    }
}

#[test]
fn refuses_bad_command_lines() {
    for (args, want) in [
        (&["--bogus"][..], "flag provided but not defined: -bogus"),
        (&["--input"], "flag needs an argument: -input"),
        (&["---input"], "bad flag syntax: ---input"),
        (&["--json=yes"], "invalid boolean value \"yes\" for -json"),
        (&["-h"], "Usage of open:"),
    ] {
        let got = flags(args).unwrap_err();
        assert!(got.starts_with(want), "{args:?}: {got}");
    }
    assert_eq!(flags(&["word"]).unwrap_err(), "");
    assert_eq!(flags(&["--", "word"]).unwrap_err(), "");
}
