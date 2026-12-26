use std::collections::HashMap;

pub fn fill(m: &mut HashMap<String, String>) {
    m.insert(
        "help.todo.append".into(),
        "todo append <N> \"text\" ## Append text to task N".into(),
    );

    m.insert(
        "help.todo.add".into(),
        "todo add \"name\" ## Append a new task".into(),
    );

    m.insert(
        "help.todo.add_at".into(),
        "todo add \"name\" -> N ## Insert task at position N".into(),
    );

    m.insert(
        "help.todo.clear".into(),
        "todo clear ## Clear ALL tasks (with confirmation)".into(),
    );

    m.insert(
        "help.todo.done".into(),
        "todo done <N> ## Mark task N as done".into(),
    );

    m.insert(
        "help.todo.edit".into(),
        "todo edit <N> \"name\" ## Rename task N".into(),
    );

    m.insert("help.todo.example1".into(), "todo ## Show all tasks".into());

    m.insert(
        "help.todo.example2".into(),
        "todo add \"Fix bug\" ## Add a new task".into(),
    );

    m.insert(
        "help.todo.example3".into(),
        "todo rm 1 ## Remove task #1".into(),
    );

    m.insert(
        "help.todo.example4".into(),
        "todo mv 5 1 ## Move task #5 to the top".into(),
    );

    m.insert(
        "help.todo.example5".into(),
        "todo rp 5 1 ## Swap task #5 with task #1".into(),
    );

    m.insert(
        "help.todo.info".into(),
        "todo info [N] ## Show all tasks or details of task N".into(),
    );

    m.insert(
        "help.todo.move".into(),
        "todo move <N> <M> ## Move task N to position M (the rest shift)".into(),
    );

    m.insert(
        "help.todo.replace".into(),
        "todo replace <N> <M> ## Swap the tasks at N and M".into(),
    );

    m.insert("help.todo.rm".into(), "todo rm <N> ## Remove task N".into());

    m.insert(
        "help.todo.show".into(),
        "todo ## Show all tasks (from future_todo.<fmt> in CWD; set with config todo format)"
            .into(),
    );

    m.insert("help.todo.title".into(), "TODO COMMANDS:".into());

    m.insert(
        "help.todo.undo".into(),
        "todo undo <N> ## Reopen task N".into(),
    );
    m.insert("help.todo.note".into(), "Stored in future_todo.<fmt> in the current directory; the format comes from config todo format.".into());
    m.insert("help.todo.example6".into(), "todo info 2 ## Show details of task 2".into());
    m.insert("help.todo.example7".into(), "todo done 2 ## Mark task 2 done".into());
    m.insert("help.todo.example8".into(), "todo undo 2 ## Reopen task 2".into());
    m.insert("help.todo.example9".into(), "todo edit 3 \"New name\" ## Rename a task".into());
    m.insert("help.todo.example10".into(), "todo append 1 \"with a note\" ## Add text to an existing task".into());
}
