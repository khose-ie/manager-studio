import { membersItemize } from "$lib/api";

const dummyMembers = [
    {
        id: 0,
        name: "Member 1",
        role: "Role 1",
        avatar: "https://images.unsplash.com/photo-1500648767791-00dcc994a43e?ixlib=rb-4.0.3&ixid=M3wxMjA3fDB8MHxwaG90by1wYWdlfHx8fGVufDB8fHx8&auto=format&fit=crop&w=687&q=80",
        active: true,
        active_due_date: "1789465467",
        created_at: "1789065767",
        updated_at: "1782065467"
    },
    {
        id: 1,
        name: "Member 2",
        role: "Role 2",
        avatar: "https://images.unsplash.com/photo-1500648767791-00dcc994a43e?ixlib=rb-4.0.3&ixid=M3wxMjA3fDB8MHxwaG90by1wYWdlfHx8fGVufDB8fHx8&auto=format&fit=crop&w=687&q=80",
        active: false,
        active_due_date: "1789465467",
        created_at: "1789065767",
        updated_at: "1782065467"
    }
];

async function loadMembers() {
    // return dummyMembers;
    return await membersItemize();
}

export async function load() {
    return { members: await loadMembers() };
}
