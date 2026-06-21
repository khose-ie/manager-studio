<script lang="ts">
  import { topics, openTopic } from '$lib/stores';
</script>

<div class="topic-list">
  {#if $topics.length === 0}
     <div class="empty">No topics yet</div>
  {:else}
    <ul>
      {#each $topics as t}
        <li class="topic-item">
          <button class="topic-button" on:click={() => openTopic(t)} on:keydown={(e) => e.key === 'Enter' && openTopic(t)} aria-label={"Open topic " + t.summary}>
            <div class="summary">{t.summary}</div>
            <div class="meta">status:{t.status} • priority:{t.priority}</div>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
.topic-list { padding:1rem; height:100%; overflow:auto }
.topic-item { margin-bottom:0.5rem; }
.topic-button { width:100%; text-align:left; padding:0.75rem; border-radius:8px; background:#fff; border:1px solid transparent; cursor:pointer; box-shadow:0 1px 0 rgba(0,0,0,0.04); }
.topic-button:hover { transform: translateY(-1px); }
.summary { font-weight:600; }
.meta { color:#666; font-size:0.85rem; margin-top:0.25rem; }
.empty { color:#888; padding:1rem; }
</style>