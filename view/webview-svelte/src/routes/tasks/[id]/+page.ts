import { commands, type MemberData, type TaskData } from "$lib/api";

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

const dummyTask: TaskData =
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
    ;

function hasKey<K extends PropertyKey>(
    obj: unknown,
    key: K
): obj is { [P in K]?: any } & Record<K, any> {
    return typeof obj === 'object' && obj !== null && key in obj;
}

async function load_task(id: string) {
    let value = dummyTask;
    let tasks = await commands.taskExecute({ RetrieveTask: id });

    if (tasks.status === "ok" && hasKey(tasks.data, "TaskData")) {
        value = tasks.data.TaskData;
    }

    if (tasks.status === "error") {
        console.error(tasks.error.description);
    }

    return value;
}

// async function load_task_comments(id: number) {
//     let comments = await taskCommentsRetrieveByTask(id);
//     return comments;
// }

// async function load_task_activities(id: number) {
//     return await taskActivitiesRetrieveByTask(id);
// }

async function load_members() {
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

export async function load({ params }) {

    let data = {
        task: await load_task(params.id),
        // taskComments: await load_task_comments(parseInt(params.id)),
        // taskActivities: await load_task_activities(parseInt(params.id)),
        members: await load_members()
    }

    return data;
}
