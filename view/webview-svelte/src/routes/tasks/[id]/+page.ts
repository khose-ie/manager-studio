import { tasksSearch } from "$lib/api";

const dummyTasks = [
    {
        id: 1,
        summary: "Task 1",
        assignee: 1,
        priority: 0,
        status: 6,
        create_at: "2024-01-01",
        update_at: "2024-01-02",
    },
    {
        id: 2,
        summary: "Task 2",
        assignee: 2,
        priority: 1,
        status: 1,
        create_at: "2024-01-03",
        update_at: "2024-01-04",
    }
];

async function load_task(id: number) {
    // return dummyTasks.find((task) => task.id === id);
    return await tasksSearch(id);
}

export async function load({ params }) {

    let data = {
        task: await load_task(parseInt(params.id))
    }

    return data;
}
