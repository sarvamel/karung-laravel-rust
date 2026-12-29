use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

laravel::db::migrations!(fn package_migrations = "database/migrations");

/// Registers the ledger's migrations and its container service.
///
/// The provider adds no configuration, console command, or schedule. A wrapper
/// package owns those.
pub struct KarungServiceProvider;

impl ServiceProvider for KarungServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(package_migrations());

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
