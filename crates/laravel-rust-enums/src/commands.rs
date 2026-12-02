//! The `make:enum` command.

use std::fs::{self, OpenOptions};
use std::io::Write as _;

use laravel::ErrorContext as _;
use laravel::console::{Console, command};
use laravel::str::Str as _;

const STUB: &str = include_str!("../stubs/enum.rs.stub");

/// Create a new translatable enum in `src/enums`.
///
/// # Errors
///
/// Fails when the name isn't a valid enum name, or the file can't be written, such as when it
/// already exists and `--force` wasn't passed.
#[command("make:enum")]
pub async fn make_enum(
    /// The enum's name, such as `OrderStatus` or `admin/UserRole`.
    name: String,
    /// Derive only `Cases`, without translations.
    #[arg(long)]
    arrayable: bool,
    /// Overwrite the file if it already exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let target = EnumFile::parse(&name).ok_or_else(|| {
        laravel::Error::msg(format!(
            "`{name}` isn't a valid enum name. Use a name such as `OrderStatus` or `admin/UserRole`."
        ))
    })?;
    let path = target.path();
    let file = laravel::config().app.base_path.join(&path);

    let parent = file.parent().unwrap_or(&file);
    fs::create_dir_all(parent).with_context(|| format!("failed to create `{}`", parent.display()))?;
    OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(force)
        .create_new(!force)
        .open(&file)
        .and_then(|mut file| file.write_all(target.render(arrayable).as_bytes()))
        .with_context(|| format!("failed to write `{path}`; pass --force to overwrite an existing file"))?;

    console.success(format!("Enum created at `{path}`."));
    console.note(
        "Next",
        format!(
            "Declare it with `pub mod {};` in `{}`.",
            target.module,
            target.parent_module()
        ),
    );
    Ok(())
}

/// Where a new enum goes: `admin/UserRole` is the `UserRole` enum in `src/enums/admin/user_role.rs`.
#[derive(Debug, PartialEq, Eq)]
struct EnumFile {
    directories: Vec<String>,
    module: String,
    type_name: String,
}

impl EnumFile {
    fn parse(name: &str) -> Option<Self> {
        let mut segments: Vec<&str> = name.trim().split(['/', '\\']).collect();
        let last = segments.pop()?;
        let last = last
            .strip_suffix("Enum")
            .filter(|base| !base.is_empty())
            .unwrap_or(last);
        if !std::iter::once(last).chain(segments.iter().copied()).all(is_identifier) {
            return None;
        }

        Some(Self {
            directories: segments.iter().map(|segment| segment.snake()).collect(),
            module: last.snake(),
            type_name: last.studly(),
        })
    }

    /// The directory the enum's file goes in, such as `src/enums/admin/`.
    fn directory(&self) -> String {
        let mut directory = String::from("src/enums/");
        for segment in &self.directories {
            directory.push_str(segment);
            directory.push('/');
        }
        directory
    }

    fn path(&self) -> String {
        format!("{}{}.rs", self.directory(), self.module)
    }

    fn parent_module(&self) -> String {
        format!("{}mod.rs", self.directory())
    }

    fn render(&self, arrayable: bool) -> String {
        let (import, derives) = if arrayable {
            ("Cases", "Cases")
        } else {
            ("{Cases, Translatable}", "Cases, Translatable")
        };
        STUB.replace("{{ derives_import }}", import)
            .replace("{{ derives }}", derives)
            .replace("{{ name }}", &self.type_name)
    }
}

fn is_identifier(segment: &str) -> bool {
    let mut chars = segment.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::EnumFile;

    #[test]
    fn places_nested_enums_in_snake_case_directories() {
        let file = EnumFile::parse("Admin/UserRoleEnum").unwrap();
        assert_eq!(file.path(), "src/enums/admin/user_role.rs");
        assert_eq!(file.type_name, "UserRole");
        assert_eq!(file.parent_module(), "src/enums/admin/mod.rs");
    }

    #[test]
    fn places_top_level_enums_in_the_enums_module() {
        let file = EnumFile::parse("OrderStatus").unwrap();
        assert_eq!(file.path(), "src/enums/order_status.rs");
        assert_eq!(file.parent_module(), "src/enums/mod.rs");
    }

    #[test]
    fn rejects_names_that_are_not_identifiers() {
        for name in ["", "1Status", "Order Status", "admin/", "../Status", "Enum/"] {
            assert_eq!(EnumFile::parse(name), None, "{name:?}");
        }
    }

    #[test]
    fn renders_the_requested_derives() {
        let file = EnumFile::parse("OrderStatus").unwrap();
        assert!(file.render(false).contains("Enum, Cases, Translatable)]"));
        let arrayable = file.render(true);
        assert!(arrayable.contains("use laravel_enums::Cases;"));
        assert!(!arrayable.contains("Translatable"));
        assert!(arrayable.contains("pub enum OrderStatus {"));
    }
}
