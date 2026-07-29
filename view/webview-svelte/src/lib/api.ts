import { invoke } from '@tauri-apps/api/core';
import type { TaskData } from '$lib/common/task';
import type { MemberData } from './common/member';

export function isTauriAvailable(): boolean {
  return typeof window !== 'undefined' && typeof (window as any).__TAURI_INTERNALS__?.invoke === 'function';
}

const MOCK_KEY = '__ontrack_mock_topics__';

export async function membersCreate(name: string): Promise<void> {
  return await invoke<void>('create_member', { name });
}

export async function membersDelete(id: number): Promise<void> {
  return await invoke<void>('delete_member', { id });
}

export async function membersUpdate(id: number, data: MemberData): Promise<void> {
  return await invoke<void>('update_member', { id, name: data.name, role: data.role, avatar: data.avatar });
}

export async function membersItemize(): Promise<MemberData[]> {
  return await invoke<MemberData[]>('itemize_members');
}

export async function membersRetrieve(id: number): Promise<MemberData> {
  return await invoke<MemberData>('retrieve_member', { id });
}

export async function tasksCreate(summary: string): Promise<void> {
  return await invoke<void>('create_task', { summary });
}

export async function tasksDelete(id: number): Promise<void> {
  return await invoke<void>('delete_task', { id });
}

export async function tasksUpdate(id: number, data: TaskData): Promise<void> {
  return await invoke<void>('update_task', { id, data });
}

export async function tasksItemize(): Promise<TaskData[]> {
  return await invoke<TaskData[]>('itemize_tasks');
}

export async function tasksRetrieve(id: number): Promise<TaskData> {
  return await invoke<TaskData>('retrieve_task', { id });
}

export async function taskActivitiesRetrieveByTask(taskId: number): Promise<any[]> {
  return await invoke<any[]>('retrieve_task_activities_by_task', { taskId });
}

export async function taskCommentsCreate(taskId: number, content: string, author: number): Promise<void> {
  return await invoke<void>('create_task_comment', { taskId, content, author });
}

export async function taskCommentsDelete(commentId: number): Promise<void> {
  return await invoke<void>('delete_task_comment', { commentId });
}

export async function taskCommentsUpdate(commentId: number, content: string): Promise<void> {
  return await invoke<void>('update_task_comment', { commentId, content });
}

export async function taskCommentsRetrieveByTask(taskId: number): Promise<any[]> {
  return await invoke<any[]>('retrieve_task_comments_by_task', { taskId });
}

export async function taskActionsCreate(taskId: number, commentId: number, summary: string, assignee: number, due_date: number): Promise<void> {
  return await invoke<void>('create_task_action', { taskId, commentId, summary, assignee, due_date });
}

export async function taskActionsDelete(actionId: number): Promise<void> {
  return await invoke<void>('delete_task_action', { actionId });
}

export async function taskActionsUpdate(actionId: number, summary: string, assignee: number, due_date: number): Promise<void> {
  return await invoke<void>('update_task_action', { actionId, summary, assignee, due_date });
}

export async function taskActionsToClose(actionId: number, remark: string): Promise<void> {
  return await invoke<void>('update_task_action_to_close', { actionId, remark });
}

export async function taskActionsToReopen(actionId: number, remark: string): Promise<void> {
  return await invoke<void>('update_task_action_to_reopen', { actionId, remark });
}

export async function taskActionsRetrieveByTask(taskId: number): Promise<any[]> {
  return await invoke<any[]>('retrieve_task_actions_by_task', { taskId });
}

export async function taskActionsRetrieveByComment(commentId: number): Promise<any[]> {
  return await invoke<any[]>('retrieve_task_actions_by_comment', { commentId });
}
