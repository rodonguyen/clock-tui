use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

#[derive(Deserialize, Serialize)]
struct LastLaunch {
    args: Vec<String>,
}

fn state_dir() -> io::Result<PathBuf> {
    dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .map(|dir| dir.join("tclock"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no user state directory"))
}

pub fn load() -> io::Result<Vec<String>> {
    let path = state_dir()?.join("last-launch.toml");
    let contents = fs::read_to_string(path).map_err(|err| {
        if err.kind() == io::ErrorKind::NotFound {
            io::Error::new(err.kind(), "no previous tclock launch")
        } else {
            err
        }
    })?;
    let last: LastLaunch = toml::from_str(&contents).map_err(io::Error::other)?;
    Ok(last.args)
}

pub fn save(args: Vec<OsString>) -> io::Result<()> {
    let args = args
        .into_iter()
        .map(|arg| arg.into_string())
        .collect::<Result<_, _>>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "arguments must be UTF-8"))?;
    let contents = toml::to_string(&LastLaunch { args }).map_err(io::Error::other)?;

    let dir = state_dir()?;
    fs::create_dir_all(&dir)?;
    let mut temp = NamedTempFile::new_in(&dir)?;
    temp.write_all(contents.as_bytes())?;
    temp.persist(dir.join("last-launch.toml"))
        .map_err(|err| err.error)?;
    Ok(())
}
