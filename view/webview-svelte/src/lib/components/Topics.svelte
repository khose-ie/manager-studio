<script lang="ts">
  import { onMount } from 'svelte';
  import { listTopics, addTopic } from '$lib/api';
  let topics: any[] = [];
  let summary = '';

  onMount(async () => {
    topics = await listTopics();
  });

  async function add() {
    if (!summary) return;
    await addTopic(summary);
    summary = '';
    topics = await listTopics();
  }
</script>

<div class="topics">
  <div class="form">
    <input placeholder="Summary" bind:value={summary} />
    <button on:click={add}>Add Topic</button>
  </div>

  <ul>
    {#each topics as t}
      <li>
        <strong>{t.summary}</strong> — status:{t.status} priority:{t.priority}
      </li>
    {/each}
  </ul>
</div>

<style>
.topics { padding: 0.5rem }
.form { display:flex; gap:0.5rem; margin-bottom:0.5rem }
input { padding:0.4rem }
button { padding:0.4rem }
</style>
