use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    time::Duration,
};

use agent_desktop_core::Deadline;

use super::{children_on_screen, selected_items_menu_button};
use crate::tree::{AXElement, surface_read};

const ITEMS: usize = 4_000;

/// A background window with a list of `ITEMS` files, then, unless it is told
/// not to, a menu button for the selected items.
struct Fixture {
    process: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Fixture {
    fn start(kind: &str, button: &str) -> Self {
        let path = std::env::var("AGENT_DESKTOP_LONG_LIST_FIXTURE").unwrap();
        let mut process = Command::new(path)
            .args([kind, &ITEMS.to_string(), button])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let input = process.stdin.take().unwrap();
        let output = BufReader::new(process.stdout.take().unwrap());
        std::thread::sleep(Duration::from_secs(2));
        Self {
            process,
            input,
            output,
        }
    }

    /// How many different items the application has built so far.
    fn built(&mut self) -> usize {
        std::thread::sleep(Duration::from_millis(300));
        writeln!(self.input, "built").unwrap();
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        line.trim().parse().unwrap()
    }

    fn window(&self, deadline: Deadline) -> AXElement {
        let pid = i32::try_from(self.process.id()).unwrap();
        let app = crate::tree::element_for_pid(pid);
        surface_read::elements(&app, "AXWindows", deadline)
            .unwrap()
            .remove(0)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn long_list(root: &AXElement, deadline: Deadline) -> (AXElement, Option<String>) {
    let mut pending = vec![root.clone()];
    while let Some(element) = pending.pop() {
        let role = surface_read::string(&element, "AXRole", deadline).unwrap();
        let children = children_on_screen(&element, role.as_deref(), deadline).unwrap();
        if children.len() > 5 {
            return (element, role);
        }
        pending.extend(children);
    }
    panic!("the fixture shows no list");
}

/// Items built to show the list, after the button search, and after the read
/// of the list's children.
fn built_by_the_searches(kind: &str, button: &str) -> [usize; 3] {
    let mut fixture = Fixture::start(kind, button);
    let deadline = Deadline::after(20_000).unwrap();
    let window = fixture.window(deadline);
    let shown = fixture.built();

    let found = selected_items_menu_button(&window, deadline);
    let after_button = fixture.built();
    let (list, role) = long_list(&window, deadline);
    children_on_screen(&list, role.as_deref(), deadline).unwrap();
    let after_children = fixture.built();

    println!("{kind} {button}: {shown} shown, {after_button} then {after_children} built");
    let found = found.unwrap_or_else(|error| panic!("{kind} {button}: {error:?}"));
    assert_eq!(found.is_some(), button == "button", "{kind}");
    [shown, after_button, after_children]
}

/// Only the accessibility reads of the searches run: no action, no pointer.
#[test]
#[ignore = "needs Accessibility permission and AGENT_DESKTOP_LONG_LIST_FIXTURE, built from tests/real-apps/long_list_fixture.swift"]
fn the_menu_searches_build_no_item_off_screen() {
    std::thread::scope(|scope| {
        for kind in ["icons", "table", "outline", "browser"] {
            for button in ["button", "no-button"] {
                scope.spawn(move || {
                    let [shown, after_button, after_children] = built_by_the_searches(kind, button);
                    assert!(shown > 0 && shown < 200, "{kind}: {shown} built to show");
                    assert_eq!(
                        [after_button, after_children],
                        [shown; 2],
                        "{kind} {button}"
                    );
                });
            }
        }
    });
}
