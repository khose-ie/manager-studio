<script lang="ts">
// props: task
// emit select event when clicked
import { createEventDispatcher } from 'svelte';
import type { Task } from '$lib/classes/task';

import { onMount } from 'svelte';

onMount(() => {
  console.log("🔥 component mounted");
});

export let task: Task;

const dispatch = createEventDispatcher();

function handleClick() {
  dispatch('select');
}
</script>

<div
  on:click={handleClick}
  style="padding: 8px; border: 1px solid #ccc; margin-bottom: 8px; cursor: pointer;"
>
  <strong>{task.summary}</strong><br />
  <small>{task.status} | {task.priority}</small>
</div>
