//! Drop the cleanup code that runs when unwinding (`TranslateOptions::remove_unwind_paths`, set by
//! `--preset=aeneas`).
//!
//! Every call, drop or assert of a regular block can unwind, and its unwind edge leads to a path
//! that drops whatever is live at that point. Because LLBC is a tree, control-flow reconstruction
//! gives each such edge its own copy of its cleanup path, so a body with `n` calls and `m` live
//! droppable locals gets `O(n * m)` cleanup statements (more with `--deallocate-all-locals`, which
//! adds `StorageDead`s at each exit of these paths). On large functions this dominates the output
//! by orders of magnitude.
//!
//! Consumers that do not model unwinding (e.g. Aeneas, which rejects `unwind_continue`) never look
//! at these paths. This pass points every unwind edge out of a regular block to a single empty
//! block that resumes unwinding. The original cleanup blocks become unreachable and are removed by
//! `update_block_indices`. Edges that already abort or resume without cleanup are left alone.
use crate::transform::TransformCtx;
use crate::transform::ctx::UllbcPass;
use crate::ullbc_ast::*;

fn is_trivial_unwind_target(block: &BlockData) -> bool {
    block.statements.is_empty()
        && matches!(
            block.terminator.kind,
            TerminatorKind::UnwindResume
                | TerminatorKind::UnwindTerminate
                | TerminatorKind::UndefinedBehavior
        )
}

fn on_unwind_mut(terminator: &mut Terminator) -> Option<&mut BlockId> {
    match &mut terminator.kind {
        TerminatorKind::Call { on_unwind, .. }
        | TerminatorKind::Drop { on_unwind, .. }
        | TerminatorKind::Assert { on_unwind, .. }
        | TerminatorKind::Panic { on_unwind, .. }
        | TerminatorKind::InlineAsm { on_unwind, .. } => Some(on_unwind),
        _ => None,
    }
}

pub struct Transform;
impl UllbcPass for Transform {
    fn should_run(&self, options: &crate::options::TranslateOptions) -> bool {
        options.remove_unwind_paths
    }

    fn transform_body(&self, _ctx: &mut TransformCtx, b: &mut ExprBody) {
        let mut resume_block: Option<BlockId> = None;
        let ids: Vec<BlockId> = b.body.indices().collect();
        for id in ids {
            if b.body[id].kind != UnwindKind::Regular {
                continue;
            }
            let span = b.body[id].terminator.span;
            let Some(&mut target) = on_unwind_mut(&mut b.body[id].terminator) else {
                continue;
            };
            if is_trivial_unwind_target(&b.body[target]) {
                continue;
            }
            let resume = *resume_block.get_or_insert_with(|| {
                b.body.push(
                    Terminator::new(span, TerminatorKind::UnwindResume)
                        .into_block(UnwindKind::Cleanup),
                )
            });
            *on_unwind_mut(&mut b.body[id].terminator).unwrap() = resume;
        }
    }
}
