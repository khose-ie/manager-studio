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
    return { members: await loadMembers() };
}
