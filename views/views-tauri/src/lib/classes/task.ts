export type Task = {
    id: number;
    summary: string;
    description?: string;
    status: string;
    priority: string;
    assign_member_id?: number;
    created_at: number;
    updated_at: number;
};
