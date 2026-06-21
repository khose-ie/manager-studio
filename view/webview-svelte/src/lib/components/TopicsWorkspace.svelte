<script lang="ts">
  import { onMount } from 'svelte';
  import TopicList from './TopicList.svelte';
  import TopicDetail from './TopicDetail.svelte';
  import { topics, topicsMode, detailVisible, selectedTopic } from '$lib/stores';
  import { listTopics, addTopic } from '$lib/api';

  onMount(async () => {
    await refresh();
  });

  async function refresh() {
    try {
      const t = await listTopics();
      topics.set(t as any);
    } catch (e) {
      console.warn('listTopics failed', e);
      topics.set([]);
    }
  }

  import { tick } from 'svelte';
  let showNew = false;
  let newSummary = '';
  let newInput: HTMLInputElement | null = null;

  function createNewTopic() {
    console.log('createNewTopic clicked');
    openNew();
  }

  function openNew() {
    console.log('openNew called');
    showNew = true;
    // focus input after render
    tick().then(() => newInput?.focus());
  }

  async function saveNew() {
    const summary = newSummary?.trim();
    if (!summary) return;
    try {
      await addTopic(summary);
      newSummary = '';
      showNew = false;
      await refresh();
    } catch (e) {
      console.warn('addTopic failed', e);
      alert('Failed to add topic: ' + e);
    }
  }

  function cancelNew() {
    newSummary = '';
    showNew = false;
  }

  function toggleMode() {
    topicsMode.update(m => m === 'list' ? 'kanban' : 'list');
  }
</script>

<div class="workspace">
  <div class="header">
    <h1>Topics</h1>
  </div>

  <div class="content">
    <TopicList />

    <div class="controls-right">
      <div class="btn-group">
        <button type="button" on:click={createNewTopic}>New Topic</button>
        <button type="button" on:click={toggleMode}>
          {$topicsMode === 'list' ? 'Switch to Kanban' : 'Switch to List'}
        </button>
      </div>

      {#if showNew}
        <div class="new-popover" role="dialog" aria-modal="true">
          <input bind:this={newInput} bind:value={newSummary} placeholder="Topic summary" on:keydown={(e) => e.key === 'Enter' && saveNew()} />
          <div class="new-actions">
            <button type="button" on:click={saveNew}>Create</button>
            <button type="button" on:click={cancelNew}>Cancel</button>
          </div>
        </div>
      {/if}
    </div>

    <div class:open={$detailVisible} class="detail-panel">
      {#if $selectedTopic}
        <TopicDetail />
      {/if}
    </div>
  </div>
</div>

<style>
.workspace { position:relative; height:100%; padding:0.5rem; display:flex; flex-direction:column; box-sizing:border-box }
.header { display:flex; align-items:center; gap:1rem; }
.content { position:relative; flex:1; }
.controls-right { position:absolute; right:1rem; top:0.75rem; z-index:9999; pointer-events:auto; }
.btn-group { display:flex; gap:0.5rem; }
.btn-group button { padding:0.4rem 0.6rem; border-radius:6px; border:none; background:#fff; box-shadow:0 1px 2px rgba(0,0,0,0.06); cursor:pointer; }
.btn-group button:hover { background:#f4f7ff; }
.new-popover { margin-top:0.5rem; background:#fff; padding:0.6rem; border-radius:8px; box-shadow:0 4px 16px rgba(0,0,0,0.08); display:flex; gap:0.5rem; align-items:center }
.new-popover input { padding:0.4rem; border:1px solid #ddd; border-radius:6px; min-width:240px }
.new-actions { display:flex; gap:0.4rem }
.detail-panel { position:absolute; top:0; bottom:0; right:0; width:75%; transform: translateX(100%); transition: transform .25s ease; box-shadow: -10px 0 30px rgba(0,0,0,0.08); background:#fff; pointer-events:auto; }
.detail-panel.open { transform: translateX(0); pointer-events:auto; }
.detail-panel:not(.open) { pointer-events:none; }
/* ensure controls visible on top */
.controls-right { display:block; }
</style>
