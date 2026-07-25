import { invoke } from '@tauri-apps/api/core';
import type { TaskData } from '$lib/common/task';
import type { MemberData } from './common/member';

export function isTauriAvailable(): boolean {
  return typeof window !== 'undefined' && typeof (window as any).__TAURI_INTERNALS__?.invoke === 'function';
}

const MOCK_KEY = '__ontrack_mock_topics__';

// function loadMockTopics(): any[] {
//   try {
//     const raw = localStorage.getItem(MOCK_KEY);
//     if (!raw) return [];
//     return JSON.parse(raw || '[]');
//   } catch (e) {
//     console.warn('Failed to load mock topics', e);
//     return [];
//   }
// }

// function saveMockTopics(topics: any[]) {
//   try {
//     localStorage.setItem(MOCK_KEY, JSON.stringify(topics));
//   } catch (e) {
//     console.warn('Failed to save mock topics', e);
//   }
// }

// export const listMembers = (): Promise<any[]> => {
//   if (isTauriAvailable()) {
//     return tauriInvoke('list_members') as Promise<any[]>;
//   }
//   return Promise.resolve([] as any[]);
// };

// export const addMember = (name: string, role: string): Promise<void> => {
//   if (isTauriAvailable()) {
//     return tauriInvoke('add_member', { name, role }) as Promise<void>;
//   }
//   return Promise.resolve();
// };

// export const removeMember = (id: number): Promise<void> => {
//   if (isTauriAvailable()) {
//     return tauriInvoke('remove_member', { id }) as Promise<void>;
//   }
//   return Promise.resolve();
// };

// export const listTopics = async (): Promise<any[]> => {
//   if (isTauriAvailable()) {
//     return tauriInvoke('list_topics') as Promise<any[]>;
//   }
//   return Promise.resolve(loadMockTopics());
// };

// export const addTopic = async (summary: string): Promise<void> => {
//   if (isTauriAvailable()) {
//     return tauriInvoke('add_topic', { summary }) as Promise<void>;
//   }
//   // fallback mock implementation for non-tauri dev (e.g. vite preview in browser)
//   const topics = loadMockTopics();
//   const id = topics.length ? Math.max(...topics.map((t: any) => t.id || 0)) + 1 : 1;
//   const newTopic = { id, summary, status: 'open', priority: 'normal', created_at: new Date().toISOString() };
//   topics.unshift(newTopic);
//   saveMockTopics(topics);
//   return Promise.resolve();
// };

export async function membersCreate(name: string, role: string): Promise<void> {
  return await invoke<void>('members_create', { name, role });
}

export async function membersUpdate(id: number, data: MemberData): Promise<void> {
  return await invoke<void>('members_update', { id, data });
}

export async function membersRemove(id: number): Promise<void> {
  return await invoke<void>('members_remove', { id });
}

export async function membersSearch(id: number): Promise<MemberData> {
  return await invoke<MemberData>('members_search', { id });
}

export async function membersList(): Promise<MemberData[]> {
  return await invoke<MemberData[]>('members_list');
}

export async function tasksCreate(summary: string): Promise<void> {
  return await invoke<void>('tasks_create', { summary });
}

export async function tasksUpdate(id: number, data: TaskData): Promise<void> {
  return await invoke<void>('tasks_update', { id, data });
}

export async function tasksRemove(id: number): Promise<void> {
  return await invoke<void>('tasks_remove', { id });
}

export async function tasksSearch(id: number): Promise<TaskData> {
  return await invoke<TaskData>('tasks_search', { id });
}

export async function tasksList(): Promise<TaskData[]> {
  return await invoke<TaskData[]>('tasks_list');
}
