use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    let directory = "../data/editorial/weekly";
    println!("cargo:rerun-if-changed={directory}");
    let mut issue_files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_file() && path.extension().is_some_and(|ext| ext == "json") {
            issue_files.push(path.canonicalize()?);
        }
    }
    issue_files.sort();

    let mut index = String::from("&[\n");
    for path in issue_files {
        index.push_str(&format!(
            "    include_str!({:?}),\n",
            path.display().to_string()
        ));
    }
    index.push_str("]\n");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::write(output.join("weekly_issues.rs"), index)
}
