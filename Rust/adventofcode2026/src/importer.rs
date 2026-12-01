use std::fs;
use std::io;
use std::path::Path;

pub fn import_file(path: impl AsRef<Path>) -> io::Result<Vec<String>> {
    let contents = fs::read_to_string(path)?;
    Ok(contents.lines().map(String::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn imports_lines_without_trimming_or_dropping_blank_lines() -> io::Result<()> {
        let path = std::env::temp_dir().join(format!(
            "adventofcode2026-importer-{}.txt",
            std::process::id()
        ));
        let cases = [
            (" first \n\nlast\n", vec![" first ", "", "last"]),
            (" first \r\n\r\nlast\r\n", vec![" first ", "", "last"]),
            ("first\n\n", vec!["first", ""]),
            ("last", vec!["last"]),
            ("\n", vec![""]),
            ("", vec![]),
        ];

        for (contents, expected) in cases {
            {
                let mut file = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)?;
                file.write_all(contents.as_bytes())?;
            }
            let actual = import_file(&path);
            fs::remove_file(&path)?;
            assert_eq!(actual?, expected);
        }
        Ok(())
    }

    #[test]
    fn reports_file_read_errors() {
        assert!(import_file(env!("CARGO_MANIFEST_DIR")).is_err());
    }
}
