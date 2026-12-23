use clap::Args;

#[derive(Args, Debug, Default)]
pub(crate) struct InteractionArgs {
    #[arg(
        long,
        global = true,
        help = "Prefer physical delivery for natural input commands and permit focus/cursor side effects. Default is strict headless semantic delivery."
    )]
    pub headed: bool,
    #[arg(
        long,
        global = true,
        help = "Answer as soon as an action is done, then keep watching for a window that takes the user's focus until that watch has run. The output closes at the answer; the process ends after the watch"
    )]
    pub answer_first: bool,
    #[arg(skip)]
    pub later: agent_desktop_core::LaterWatch,
}
