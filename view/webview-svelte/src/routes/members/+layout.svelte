<script>
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import { commands } from "$lib/api";
    import MemberTable from "./MemberTable.svelte";

    let { data, children } = $props();

    const layout_path = "/members";

    let createMemberValue = $state("");

    /**
     * @param {string} name The name of the member to be created.
     */
    function createMember(name) {
        if (name === "") return;

        commands.memberExecute({ CreateMember: name });
        goto(layout_path, { noScroll: true, invalidateAll: true });
    }
</script>

<!-- This section handles global click events on the body element.
     It checks if a click occurred outside the component and disables the menu visibility if necessary.
     It also initializes the click event state after each click on the body. -->
<!-- <svelte:body
    onclick={() => page.url.pathname !== layout_path && goto(layout_path, { noScroll: true })}
/> -->

<!-- This section handles global keydown events on the window object.
     It listens for the "Escape" key and disables the menu visibility when the key is pressed. -->
<svelte:window
    onkeydown={(e) => {
        switch (e.key) {
            case "Escape":
                page.url.pathname !== layout_path && goto(layout_path, { noScroll: true });
                break;
        }
    }}
/>

<!-- <TaskSpace tasks={data.tasks} /> -->
<div class="ui grid">
    <div class="row">
        <div class="column">
            <div style="font-size:x-large; font-weight:bold;">Members</div>
        </div>
    </div>
    <div class="row">
        <div class="ten wide column">
            <div class="ui fluid action input">
                <input
                    type="text"
                    bind:value={createMemberValue}
                    onkeydown={(e) =>
                        e.key === "Enter" &&
                        (createMember(createMemberValue), (createMemberValue = ""))}
                />
                <button
                    class="ui small teal right labeled icon button"
                    onclick={() => (createMember(createMemberValue), (createMemberValue = ""))}
                    onkeydown={(e) =>
                        e.key === "Enter" &&
                        (createMember(createMemberValue), (createMemberValue = ""))}
                >
                    <i class="icon fa-solid fa-plus"></i>
                    Create
                </button>
            </div>
        </div>
        <div class="column"></div>
    </div>
    <div class="row">
        <div class="column">
            <MemberTable members={data.members} />
        </div>
    </div>
</div>
{@render children()}
