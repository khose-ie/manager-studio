<script lang="ts">
import { onMount } from 'svelte';
import { invoke } from '@tauri-apps/api/core';
import TaskItem from '$lib/components/task/task-item.svelte';
import type { Task } from '$lib/classes/task';

let tasks: Task[] = [];
let loading = true;
let error: string | null = null;

async function loadTasks() {
  try {
    tasks = await invoke('get_tasks');
  } catch (e) {
    error = String(e);
  } finally {
    loading = false;
  }
}

onMount(loadTasks);

function handleSelect(task: Task) {
  console.log("选中:", task);
}
</script>

{#if loading}
  <p>Loading...</p>
{:else if error}
  <p style="color:red;">{error}</p>
{:else}
  {#if tasks.length === 0}
    <p>暂无任务</p>
  {:else}
    {#each tasks as task}
      <TaskItem {task} on:select={(e) => handleSelect(e.detail)} />
    {/each}
  {/if}
{/if}
