export interface MemberData {
    id: number;
    name: string;
    role: string | null;
    avatar: string | null;
    active: boolean;
    active_due_date: number | null;
    created_at: number;
    updated_at: number;
}
