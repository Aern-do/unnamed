use std::io::{stdout, Stdout};

use tracing::subscriber::set_global_default;
use tracing_subscriber::{layer::SubscriberExt, EnvFilter, Registry};
use tracing_tree::HierarchicalLayer;

use unnamed_ast::{AstCtx, Program};
use unnamed_common::{AsReport, Report, SourceIdx, Sources};
use unnamed_dump::{ir::Dump as IrDump, Theme as DumpTheme};
use unnamed_ir::{Ir, IrDb};
use unnamed_lexer::{Lexer, Token};
use unnamed_lower::{register_primitives, Lower};
use unnamed_middle::{resolve_names::ResolveNames, Pass};
use unnamed_parser::{Parse, Parser};
use unnamed_tree::{Theme as TreeTheme, Tree};

const SOURCE: &str = r#"
    struct Vec3 {
        xy: Vec3,
        z: int32
    }
"#;

fn unwrap_or_report<T>(result: Result<T, Report>, sources: &Sources) -> T {
    match result {
        Ok(value) => value,
        Err(report) => {
            report.eprint(sources).expect("failed to print report");
            std::process::exit(1);
        }
    }
}

fn unwrap_or_into_report<T, E: AsReport>(result: Result<T, E>, sources: &Sources) -> T {
    unwrap_or_report(result.map_err(|err| err.as_report()), sources)
}

fn setup_logging() {
    // TODO: replace with custom library based on unnamed-tree for consistency
    let layer = HierarchicalLayer::new(4)
        .with_targets(false)
        .with_bracketed_fields(true);

    let subscriber = Registry::default()
        .with(EnvFilter::new("trace"))
        .with(layer);

    set_global_default(subscriber).expect("failed to set subscriber");
}

fn lex<'s>(source: &'s str, source_idx: SourceIdx, sources: &Sources) -> Vec<Token<'s>> {
    let lexer = Lexer::new(source, source_idx);
    unwrap_or_into_report(lexer.collect::<Result<Vec<_>, _>>(), sources)
}

fn parse(tokens: Vec<Token>, sources: &Sources) -> (Program, AstCtx) {
    let mut parser = Parser::new(tokens);
    let mut ast_ctx = AstCtx::new();
    let ast = unwrap_or_into_report(Program::parse(&mut parser, &mut ast_ctx), sources);
    (ast, ast_ctx)
}

fn dump_ir(ir: &Ir, ir_db: &IrDb, tree: &mut Tree<Stdout>) {
    let node = ir.dump(ir_db);
    node.print(tree, DumpTheme::DEFAULT)
        .expect("failed to dump IR");
}

fn run_passes<I>(
    mut input: I,
    passes: &mut [&mut dyn Pass<I>],
    db: &mut IrDb,
) -> Result<I, Report> {
    for pass in passes {
        input = pass.run(input, db)?;
    }
    Ok(input)
}

fn main() {
    setup_logging();

    let mut sources = Sources::new();
    let source_id = sources.push(SOURCE, "memory");

    let tokens = lex(SOURCE, source_id, &sources);
    let (ast, ast_ctx) = parse(tokens, &sources);

    let mut ir_db = IrDb::new();
    register_primitives(&mut ir_db);
    let ir = unwrap_or_report(ast.lower(&ast_ctx, &mut ir_db), &sources);

    let mut stdout = stdout();
    let mut tree = Tree::new(TreeTheme::UNICODE, 3, &mut stdout);

    dump_ir(&ir, &ir_db, &mut tree);

    let mut resolve_names = ResolveNames;

    let ir = unwrap_or_report(
        run_passes(ir, &mut [&mut resolve_names], &mut ir_db),
        &sources,
    );

    dump_ir(&ir, &ir_db, &mut tree);
}
