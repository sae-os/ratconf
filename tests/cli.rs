use std::{env, fs, path::PathBuf, process::Command};

struct Project(PathBuf);

impl Project {
    fn new(name: &str) -> Self {
        let root = env::temp_dir().join(format!("ratconf-{name}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let project = Self(root);
        fs::create_dir(project.0.join("kernel")).unwrap();
        project.write("SBuild.toml", "[config]\nroots=['kernel/SBuild.toml']");
        project.write(
            "kernel/SBuild.toml",
            "[module]\nid='kernel'\n[config]\nfiles=['SConfig.toml']",
        );
        project.write("kernel/Cargo.toml", "[features]\nserial=[]");
        project.write("kernel/SConfig.toml", "[module]\nid='io'\nname='IO'\n[[option]]\nid='serial'\nname='Serial'\ntype='bool'\ndefault=false\nfeature='serial'");
        project
    }

    fn write(&self, path: &str, data: &str) {
        fs::write(self.0.join(path), data).unwrap();
    }

    fn run(&self, args: &[&str], success: bool) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_ratconf"))
            .current_dir(&self.0)
            .args(args)
            .env("KCONFIG_SEED", "42")
            .output()
            .unwrap();
        assert_eq!(output.status.success(), success, "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn workspace_and_module_agree() {
    let project = Project::new("roots");
    project.write(".config", "[io]\nserial=true");
    assert_eq!(project.run(&["features"], true), "serial\n");
    let config = project.0.join(".config");
    assert_eq!(
        project.run(
            &[
                "--root",
                "kernel",
                "features",
                "--config",
                config.to_str().unwrap()
            ],
            true
        ),
        "serial\n"
    );
    project.run(&["check"], true);
    project.run(&["--root", "kernel", "check"], true);
    project.write("kernel/Cargo.toml", "[features]\nunknown=[]");
    project.run(&["--root", "kernel", "check"], false);
    project.write("SBuild.toml", "[config]\nroots=[]");
    project.run(&["features"], false);
    project.run(&["check"], false);
}

#[test]
fn custom_outputs_stay_with_the_active_file() {
    let project = Project::new("paths");
    let run = |cmd, ok| project.run(&["--config", "local.toml", "--root", "kernel", cmd], ok);
    run("features", false);
    run("defconfig", false);
    run("olddefconfig", true);
    let active = project.0.join("kernel/local.toml");
    let first = fs::read(&active).unwrap();
    run("randconfig", true);
    assert_eq!(
        fs::read(project.0.join("kernel/local.toml.old")).unwrap(),
        first
    );
    assert!(project.0.join("kernel/local.toml.cargo.toml").exists());
    assert!(!project.0.join("kernel/.config").exists());
    assert!(!project.0.join(".config").exists());
    project.run(&["--root"], false);
    project.run(&["features", "--config", "a", "--config", "b"], false);
}
