<script>
    import Activities from "$lib/components/Activities.svelte";
    import Comments from "$lib/components/Comments.svelte";

    const items = [{ name: "Comments" }, { name: "Actions" }, { name: "Activities" }];

    let activeTab = $state(0);
</script>

<div class="ui top attached tabular menu">
    {#each items as item, index}
        <span
            class="item {activeTab == index ? 'active' : ""}"
            role="button"
            tabindex="0"
            onclick={() => (activeTab = index)}
            onkeydown={(e) => e.key === "Enter" && (activeTab = index)}
        >
            {item.name}
        </span>
    {/each}
</div>

<div class="ui bottom attached tab segment {activeTab === 0 ? 'active' : ''}" data-tab="one">
    <Comments/>
</div>

<div class="ui bottom attached tab segment {activeTab === 1 ? 'active' : ''}" data-tab="two">
    <p>content two</p>
</div>

<div class="ui bottom attached tab segment {activeTab === 2 ? 'active' : ''}" data-tab="two">
    <Activities/>
</div>
