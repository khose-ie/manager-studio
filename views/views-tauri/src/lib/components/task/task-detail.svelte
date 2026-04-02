<script lang="ts">
// show task detail
// allow changing status
// emit updated event after change

import { createEventDispatcher } from 'svelte';
import { updateTaskStatus } from '$lib/commands/task';
import type { Task } from '$lib/classes/task';

export let selectedTask: Task;

const dispatch = createEventDispatcher();

const statuses = [
  "new",
  "in_progress",
  "delay",
  "postponed",
  "blocked",
  "canceled",
  "done"
];

async function handleChange(event: Event) {
  const status = (event.target as HTMLSelectElement).value;
  await updateTaskStatus(selectedTask.id, status);
  dispatch('updated');
}
</script>

<h2>Detail</h2>

<div>
  <p><strong>{selectedTask.summary}</strong></p>
  <p>{selectedTask.description}</p>

  <label>Status:</label>
  <select on:change={handleChange} bind:value={selectedTask.status}>
    {#each statuses as s}
      <option value={s}>{s}</option>
    {/each}
  </select>
</div>
