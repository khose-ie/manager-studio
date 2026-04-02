import { invoke } from '@tauri-apps/api/core';
import type { Task } from '$lib/classes/task';

export async function getTasks(): Promise<Task[]> {
  return await invoke("get_tasks");
}

export async function updateTaskStatus(id: number, status: string) {
  return await invoke("update_task_status", { id, status });
}
