import { writable } from 'svelte/store';

export type Topic = {
  id: number;
  summary: string;
  description?: string | null;
  status: number;
  priority: number;
  assign_member_id: number;
  created_at: number;
  updated_at: number;
};

export const topics = writable<Topic[]>([]);
export const selectedTopic = writable<Topic | null>(null);
export const sidebarWide = writable<boolean>(true);
export const topicsMode = writable<'list' | 'kanban'>('list');
export const detailVisible = writable<boolean>(false);
export const activeModule = writable<'topics' | 'members' | 'settings'>('topics');

export const commentsStore = writable<Record<number, Array<{id:number, content:string, author:number, created_at:number, hasTask?:boolean}>>>({});

export function openTopic(topic: Topic) {
  selectedTopic.set(topic);
  detailVisible.set(true);
}

export function closeDetail() {
  detailVisible.set(false);
}
