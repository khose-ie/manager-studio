import { commands, type TaskData, type TaskResponse, type MemberData } from "$lib/api";

const dummyMembers: MemberData[] = [
    {
        id: "0",
        name: "Member 1",
        role: "Role 1",
        avatar: null,
        active: true,
        activeDueDate: null,
        createdAt: "2024-01-01",
        updatedAt: "2024-01-02",
    }
];

const dummyTasks: TaskData[] = [
    {
        id: "1",
        summary: "Task 1",
        description: "Description 1",
        priority: "0",
        status: "6",
        assignee: "1",
        dueDate: "2024-01-03",
        createdAt: "2024-01-01",
        updatedAt: "2024-01-02",
    }
];

function hasKey<K extends PropertyKey>(
    obj: unknown,
    key: K
): obj is { [P in K]?: any } & Record<K, any> {
    return typeof obj === 'object' && obj !== null && key in obj;
}

async function loadTasks() {
    let value = dummyTasks;
    let tasks = await commands.taskExecute("ItemizeTasks");

    console.log(tasks);
    if (tasks.status === "ok" && hasKey(tasks.data, 'TaskList')) {
        value = tasks.data.TaskList;
    }

    if (tasks.status === "error") {
        console.error(tasks.error.description);
    }

    return value;
}

async function loadMembers() {
    let value = dummyMembers;
    let members = await commands.memberExecute("ItemizeMembers");
    
    if (members.status === "ok" && hasKey(members.data, 'MemberList')) {
        value = members.data.MemberList;
    }

    if (members.status === "error") {
        console.error(members.error.description);
    }

    return value;
}

export async function load() {
    return { tasks: await loadTasks(), members: await loadMembers() };
}
