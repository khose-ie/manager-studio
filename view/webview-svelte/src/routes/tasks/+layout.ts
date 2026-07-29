import { tasksItemize } from "$lib/api";

const dummyMembers = [
    {
        id: 0,
        name: "Member 1",
        role: "Role 1",
    },
    {
        id: 1,
        name: "Member 2",
        role: "Role 2",
    }
];

const dummyTasks = [
    {
        id: 1,
        summary: "Task 1",
        assignee: 1,
        priority: 0,
        status: 6,
        createTime: "2024-01-01",
        updateTime: "2024-01-02",
    },
    {
        id: 2,
        summary: "Task 2",
        assignee: 2,
        priority: 1,
        status: 1,
        createTime: "2024-01-03",
        updateTime: "2024-01-04",
    }
];


async function loadTasks() {
    // return dummyTasks;
    return await tasksItemize();
}

async function loadMembers() {
    return dummyMembers;
    // return await tasksList();
}

export async function load() {
    return { tasks: await loadTasks(), members: await loadMembers() };
}
