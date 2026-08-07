import { commands, type MemberData } from "$lib/api";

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

function hasKey<K extends PropertyKey>(
    obj: unknown,
    key: K
): obj is { [P in K]?: any } & Record<K, any> {
    return typeof obj === 'object' && obj !== null && key in obj;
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
    return { members: await loadMembers() };
}
