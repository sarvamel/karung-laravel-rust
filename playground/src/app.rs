use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use karung_laravel::KarungServiceProvider;

pub(crate) fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(KarungServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", home);
            });
        })
}

async fn home() -> &'static str {
    "karung playground"
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::container::resolve;
    use laravel::testing::prelude::*;

    use karung_laravel::{ApplyStock, Ledger};

    fn create() -> Application {
        configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
            .refresh_database()
            .create()
    }

    #[laravel::test(app = create)]
    async fn the_home_route_responds(app: Application) {
        app.get("/").await.assert_ok().assert_see("karung playground");
    }

    #[laravel::test(app = create)]
    async fn the_ledger_service_works(_app: Application) -> laravel::Result<()> {
        let ledger = resolve::<Ledger>().await.unwrap();

        ledger
            .apply(ApplyStock::new("sku:TEA-01", "main", 2, "receive"))
            .await?;

        let balance = ledger.balance("sku:TEA-01", "main").await?;

        assert_eq!(balance.map(|balance| balance.quantity), Some(2));

        Ok(())
    }
}
