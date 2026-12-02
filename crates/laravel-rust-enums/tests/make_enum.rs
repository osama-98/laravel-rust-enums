mod common;

use laravel::testing::prelude::*;

#[laravel::test]
async fn make_enum_writes_the_enum_and_refuses_to_overwrite_it() {
    let root = tempfile::tempdir().unwrap();
    let app = common::configure()
        .with_envs([("APP_BASE_PATH", root.path().to_str().unwrap())])
        .create();
    let path = "src/enums/admin/user_role.rs";

    app.command("make:enum admin/UserRoleEnum")
        .await
        .assert_successful()
        .assert_error_output_contains(&format!("Enum created at `{path}`."))
        .assert_error_output_contains("pub mod user_role;");
    let written = std::fs::read_to_string(root.path().join(path)).unwrap();
    assert!(written.contains("pub enum UserRole {"));
    assert!(written.contains("Enum, Cases, Translatable)]"));

    std::fs::write(root.path().join(path), "// edited").unwrap();
    app.command("make:enum admin/UserRole")
        .await
        .assert_failed()
        .assert_error_output_contains("--force");
    assert_eq!(std::fs::read_to_string(root.path().join(path)).unwrap(), "// edited");

    app.command("make:enum admin/UserRole --arrayable --force")
        .await
        .assert_successful();
    let written = std::fs::read_to_string(root.path().join(path)).unwrap();
    assert!(written.contains("use laravel_enums::Cases;"));
}

#[laravel::test(app = common::create)]
async fn make_enum_rejects_invalid_names(app: Application) {
    app.command("make:enum ../Status")
        .await
        .assert_failed()
        .assert_error_output_contains("isn't a valid enum name");
}
