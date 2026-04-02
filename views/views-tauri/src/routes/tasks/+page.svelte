<script lang="ts">
  import { onMount } from 'svelte';
  import { getTasks } from '$lib/commands/task';
  import TaskItem from '$lib/components/task/task-item.svelte';
  import TaskDetail from '$lib/components/task/task-detail.svelte';
  import type { Task } from '$lib/classes/task';

  let tasks: Task[] = [];
  let selectedTask: Task | null = null;

  async function loadTasks() {
console.log("before invoke");
const r = await getTasks();
    const result = await getTasks();
    console.log("tasks:", result);
console.log("after invoke:", result);    tasks = result;
  }


  
  function handleSelect(task: Task) {
    selectedTask = task;
  }

  onMount(loadTasks);

console.log("page script loaded");
</script>

<h1>Tasks</h1>

<p>test fff</p>

<div style="display: flex; gap: 20px;">
  <!-- 左边列表 -->
  <div style="flex: 1;">
    {#each tasks as task}
      <TaskItem {task} on:select={() => handleSelect(task)} />
    {/each}
  </div>

  <!-- 右边详情 -->
  <div style="flex: 1;">
    {#if selectedTask}
      <TaskDetail {selectedTask} on:updated={loadTasks} />
    {/if}
  </div>
</div>
