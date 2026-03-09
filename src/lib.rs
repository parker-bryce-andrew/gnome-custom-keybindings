use std::process::Command;
use std::process::Output;

#[cfg(feature = "flatpak")]
use dconf_rs_flatpak::get_string;
#[cfg(feature = "flatpak")]
use dconf_rs_flatpak::set_string;

#[cfg(not(feature = "flatpak"))]
use dconf_rs::get_string;
#[cfg(not(feature = "flatpak"))]
use dconf_rs::set_string;

/// A custom binding that was defined in custom-keybindings. Modifying these
/// values does not change the defined values in dconf, and this is just a cached
/// value
#[derive(Debug, Clone)]
pub struct CustomBinding {
    pub path: String,
    pub binding: String,
    pub command: String,
    pub name: String,
}

/// Returns all currently defined bindings that were successfully queried and parsed
pub fn get_bindings() -> Vec<CustomBinding> {
    if let Ok(test) = get_string("/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings")
    {
        let test = test.replace("[", "");
        let test = test.replace("]", "");
        let test = test.replace(" ", "");

        let test: Vec<String> = test
            .split(",")
            .into_iter()
            .map(|v| v.into())
            .filter(|v: &String| v.len() != 0)
            .collect();

        test.into_iter()
            .map(|v| {
                let temp = (
                    v.clone(),
                    get_string(&format!("{}binding", v)),
                    get_string(&format!("{}command", v)),
                    get_string(&format!("{}name", v)),
                );

                temp
            })
            .filter(|v| v.1.is_ok() && v.2.is_ok() && v.3.is_ok())
            .map(|(path, binding, command, name)| CustomBinding {
                path: path,
                binding: binding.unwrap(),
                command: command.unwrap(),
                name: name.unwrap(),
            })
            .collect()
    } else {
        vec![]
    }
}

/// Attempts to find the next available path in the default format for gnome.
///
/// Returns (suffix, full_path)
fn determine_next_path() -> (String, String) {
    let current = get_bindings();

    let current_paths: Vec<String> = current
        .iter()
        .map(|v| {
            let suffix = v.path.split("/").filter(|v| v.len() != 0).last().unwrap();

            suffix.into()
        })
        .collect();

    let mut i = current_paths.len();
    let mut suffix;

    'conflict_avoidance: loop {
        suffix = format!("custom{}", i);
        i += 1;

        if !current_paths.contains(&suffix) {
            break 'conflict_avoidance;
        }
    }

    (
        suffix.clone(),
        format!(
            "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/{}/",
            suffix
        ),
    )
}

/// Adds a keyboard shorcut/binding for Gnome.
///
/// binding - The keys to be bound. See the format set in dconf or compare to already set values for this parameter
///
/// command - The terminal command to execute. ex. `/usr/bin/firefox`, `/usr/bin/gnome-terminal`, etc
///
/// name - A label to add to the shortcut for future reference.
pub fn add_binding<'a>(
    binding: &'a str,
    command: &'a str,
    name: &'a str,
) -> Result<CustomBinding, String> {
    let (_suffix, next_new_path) = determine_next_path();

    let mut current_list: Vec<String> = get_bindings().iter().map(|v| v.path.clone()).collect();

    current_list.push(next_new_path.clone());

    let mut after = serde_json::to_string(&current_list).unwrap();
    after = after.replace("\"", "\'");
    after = after.replace(",", ", ");

    set_string(&format!("{}binding", next_new_path), &binding)?;
    set_string(&format!("{}command", next_new_path), &command)?;
    set_string(&format!("{}name", next_new_path), &name)?;

    // This was taken directly from dconf_rs. The set_string method was failing because it slightly modified the string.
    #[allow(unused)]
    let mut cmd: Command = Command::new("dconf");

    #[cfg(feature = "flatpak")]
    {
        cmd = Command::new("flatpak-spawn");

        cmd.arg("--host").arg("dconf");
    }

    cmd.args(&[
        "write",
        "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings",
        &after,
    ]);

    match cmd.output() {
        Ok(output) => {
            let temp = format!(
                "status: {:?}, stdout: {:?}, stderr: {:?}",
                output.status,
                get_st_data(output.stdout),
                get_st_data(output.stderr)
            );

            println!("{temp}");

            if temp.contains("org.freedesktop.DBus.Error.ServiceUnknown") {
                Err(format!("{}: {:?}", "Unable to set key".to_string(), temp))?
            }
        }
        Err(e) => Err(format!("{}: {e:?}", "Unable to set key".to_string()))?,
    };

    let temp = CustomBinding {
        path: next_new_path,
        binding: binding.into(),
        command: command.into(),
        name: name.into(),
    };

    Ok(temp)
}

fn get_st_data(output: Vec<u8>) -> String {
    let vs = output;
    String::from_utf8(vs)
        .unwrap()
        .replace("\'", "")
        .replace("\n", "")
}
