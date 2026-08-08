export const taskPriority = [
    { text: "Critical", color: "red", icon: "fa-solid fa-angles-up" },
    { text: "High", color: "red", icon: "fa-solid fa-angle-up" },
    { text: "Medium", color: "orange", icon: "fa-solid fa-bars" },
    { text: "Low", color: "green", icon: "fa-solid fa-angle-down" },
    { text: "Backlog", color: "green", icon: "fa-solid fa-angles-down" },
];

export const taskStatus = [
    { text: "New", color: "grey" },
    { text: "Not Ready", color: "yellow" },
    { text: "Discussing", color: "violet" },
    { text: "To do", color: "teal" },
    { text: "In Progress", color: "blue" },
    { text: "Delayed", color: "orange" },
    { text: "Blocked", color: "red" },
    { text: "Postponed", color: "brown" },
    { text: "Canceled", color: "olive" },
    { text: "Done", color: "green" },
];

export interface TaskField
{
    id: string;
    summary: string;
    description: string;
    assignee: string;
    priority: string;
    status: string;
    due_date: string;
    created_at: string;
    updated_at: string;
}

export interface TaskData {
    id: number;
    summary: string;
    description: string | null;
    assignee: number | null;
    priority: number;
    status: number;
    due_date: number | null;
    created_at: number;
    updated_at: number;
}


