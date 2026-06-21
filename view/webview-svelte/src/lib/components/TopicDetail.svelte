<script lang="ts">
  import { selectedTopic, commentsStore, detailVisible, closeDetail } from '$lib/stores';
  let tab: 'comments' | 'tasks' = 'comments';

  $: topic = $selectedTopic;

  $: if (topic) {
    commentsStore.update(store => {
      if (!store[topic.id]) {
        const sample = [
          { id: 1, content: '梳理当前设计模式（张三负责）', author: 1, created_at: Date.now(), hasTask: true },
          { id: 2, content: '讨论 API 边界', author: 1, created_at: Date.now(), hasTask: false },
          { id: 3, content: '决定发布节奏（李四负责）', author: 2, created_at: Date.now(), hasTask: true }
        ];
        store[topic.id] = sample;
      }
      return store;
    });
  }

  function close() { closeDetail(); }
</script>

{#if topic}
<div class="panel">
  <div class="header">
    <button on:click={close}>Close</button>
    <h3>{topic.summary}</h3>
  </div>

  <div class="body">
    <div class="left">
      <h4>Info</h4>
      <p>{topic.description ?? 'No description'}</p>
      <div class="meta">Status: {topic.status} • Priority: {topic.priority}</div>
    </div>
    <div class="right">
      <div class="tabs">
        <button class:active={tab==='comments'} on:click={() => tab = 'comments'}>Comments</button>
        <button class:active={tab==='tasks'} on:click={() => tab = 'tasks'}>Tasks</button>
      </div>
      {#if tab === 'comments'}
        <div class="comments">
          {#each $commentsStore[topic.id] ?? [] as c}
            <div class="comment {c.hasTask ? 'has-task' : ''}">
              <div class="content">{c.content}</div>
            </div>
          {/each}
        </div>
      {:else}
        <div class="tasks">Tasks view (not implemented)</div>
      {/if}
    </div>
  </div>
</div>
{/if}

<style>
.panel { height:100%; display:flex; flex-direction:column; background:#f9fbff; padding:1rem; overflow:auto; box-sizing:border-box }
.header { display:flex; align-items:center; gap:1rem; }
.body { display:flex; gap:1rem; margin-top:1rem; }
.left { width:60%; background:#fff; padding:1rem; border-radius:8px; box-sizing:border-box }
.right { width:40%; background:#fff; padding:1rem; border-radius:8px; display:flex; flex-direction:column; box-sizing:border-box }
.tabs { display:flex; gap:0.5rem; margin-bottom:0.5rem; }
.tabs button { padding:0.4rem 0.6rem; border:none; border-radius:6px; background:#eee; cursor:pointer }
.tabs button.active { background:#ddd; font-weight:600; }
.comment { padding:0.6rem; border-radius:6px; margin-bottom:0.5rem; }
.comment.has-task { border-left:4px solid #5b8def; background:#f0f6ff; }
</style>