use std::{
    io::stdout,
    process::{self},
};
use tracing::subscriber::set_global_default;
use tracing_subscriber::{layer::SubscriberExt, EnvFilter, Registry};
use tracing_tree::HierarchicalLayer;
use unnamed_ast::{AstCtx, Program};
use unnamed_common::{IntoReport, Source, SourceCache};
use unnamed_dump::{ast::Dump, Theme as DumpTheme};
use unnamed_lexer::Lexer;
use unnamed_parser::{Parse, Parser};
use unnamed_tree::{Theme as TreeTheme, Tree};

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

    const SOURCE: &'static str = r#"
        struct Vec2 {
            x: int32,
            y: int32,
        }
        
        fn new(x: int32, y: int32): Vec2 {
            Vec2 { x, y }
        }

        fn add(lhs: Vec2, rhs: Vec2): Vec2 {
            Vec2 {
                x: lhs.x + rhs.x,
                y: lhs.y + rhs.y
            }
        }
    "#;

    let mut source_cache = SourceCache::new();
    let source = Source::new(SOURCE, "test.unnamed");

    source_cache.insert(source);

    let lexer = Lexer::new(source);
    let tokens = unwrap_or_report(lexer.collect::<Result<Vec<_>, _>>(), &source_cache, source);

    let mut parser = Parser::new(tokens);
    let mut ast_ctx = AstCtx::new();

    let ast = unwrap_or_report(
        Program::parse(&mut parser, &mut ast_ctx),
        &source_cache,
        source,
    );
    let node = ast.dump(&ast_ctx);

    let mut stdout = stdout();
    let mut tree = Tree::new(TreeTheme::UNICODE, 3, &mut stdout);

    node.print(&mut tree, DumpTheme::DEFAULT)
        .expect("failed to dump ast");
}
