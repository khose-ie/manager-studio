import { commands, type TaskData, type MemberData } from "$lib/api";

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

async function loadTasks() {
    let value = dummyTasks;
    let tasks = await commands.itemizeTasks();

    if (tasks.status === "ok") {
        value = tasks.data;
    } else if (tasks.status === "error") {
        console.error(tasks.error.description);
    }

    return value;
}

async function loadMembers() {
    let value = dummyMembers;
    let members = await commands.itemizeMembers();

    if (members.status === "ok") {
        value = members.data;
    } else if (members.status === "error") {
        console.error(members.error.description);
    }

    return value;
}

export async function load() {
    return { tasks: await loadTasks(), members: await loadMembers() };
}
