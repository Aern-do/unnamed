use std::process::{self};
use tracing::subscriber::set_global_default;
use tracing_subscriber::{layer::SubscriberExt, EnvFilter, Registry};
use tracing_tree::HierarchicalLayer;
use unnamed_common::{IntoReport, Source, SourceCache};

fn unwrap_or_report<T, E: IntoReport>(
    result: Result<T, E>,
    cache: &SourceCache,
    source: Source,
) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            let report = error.into_report(source);
            report.eprint(cache).expect("failed to print report");

            process::exit(1);
        }
    }
}

fn setup_logging() {
    // TODO: should be replaced with with custom library based on unnamed-tree for consistency
    let layer = HierarchicalLayer::new(4)
        .with_targets(false)
        .with_bracketed_fields(true);

    let subscriber = Registry::default()
        .with(EnvFilter::new("trace"))
        .with(layer);

    set_global_default(subscriber).expect("failed to set subscriber");
}

fn main() {
    setup_logging();
}
