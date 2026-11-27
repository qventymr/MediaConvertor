use std::{env, fs, io, path::PathBuf, process::Command};

fn resource_compiler() -> io::Result<PathBuf> {
    if let Some(path) = env::var_os("RC") {
        return Ok(path.into());
    }
    if let Some(paths) = env::var_os("PATH")
        && let Some(path) = env::split_paths(&paths)
            .map(|path| path.join("rc.exe"))
            .find(|path| path.is_file())
    {
        return Ok(path);
    }
    let kits = env::var_os("WindowsSdkDir")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(
                env::var_os("ProgramFiles(x86)")
                    .unwrap_or_else(|| "C:\\Program Files (x86)".into()),
            )
            .join("Windows Kits/10")
        });
    let mut versions: Vec<_> = fs::read_dir(kits.join("bin"))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    versions.sort();
    versions
        .into_iter()
        .rev()
        .map(|path| path.join("x64/rc.exe"))
        .find(|path| path.is_file())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Windows SDK resource compiler rc.exe is required",
            )
        })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=shell.def");
    println!("cargo:rerun-if-changed=assets/mediaconvertor.ico");
    println!("cargo:rerun-if-env-changed=RC");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let root = env::var("CARGO_MANIFEST_DIR")?;
        let output = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?);
        let icon = PathBuf::from(&root).join("assets/mediaconvertor.ico");
        let resource = output.join("application.rc");
        let compiled = output.join("application.res");
        fs::write(
            &resource,
            format!(
                "101 ICON \"{}\"\n",
                icon.display().to_string().replace('\\', "/")
            ),
        )?;
        let status = Command::new(resource_compiler()?)
            .arg("/nologo")
            .arg("/fo")
            .arg(&compiled)
            .arg(&resource)
            .status()?;
        if !status.success() {
            return Err("Windows icon resource compilation failed".into());
        }
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{root}/app.manifest");
        println!("cargo:rustc-link-arg-cdylib=/DEF:{root}/shell.def");
        println!("cargo:rustc-link-arg-bins={}", compiled.display());
        println!("cargo:rustc-link-arg-cdylib={}", compiled.display());
    }
    Ok(())
}
