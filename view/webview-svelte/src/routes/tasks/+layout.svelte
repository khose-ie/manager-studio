<script>
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import { commands } from "$lib/api";
    import { taskPriority, taskStatus } from "$lib/common/task";
    import DropdownButton from "$lib/components/DropdownButton.svelte";
    import DropdownSelection from "$lib/components/DropdownSelection.svelte";
    import TaskTable from "./TaskTable.svelte";

    let { data, children } = $props();

    const layout_path = "/tasks";

    const openStatus = [
        { text: "Open", color: "primary", min: 0, max: 8 },
        { text: "Closed", color: "grey", min: 8, max: 10 },
    ];

    let openSelected = $state(false);
    let openSelectedIndex = $state(0);

    let statusSelected = $state(false);
    let statusSelectedIndex = $state(0);

    let assigneeSelected = $state(false);
    let assigneeSelectedIndex = $state(0);

    let prioritySelected = $state(false);
    let prioritySelectedIndex = $state(0);

    $effect(() => {
        // console.log("openSelected:", openSelected);
        // console.log("openSelectedIndex:", openSelectedIndex);
        // console.log("statusSelected:", statusSelected);
        // console.log("statusSelectedIndex:", statusSelectedIndex);
        // console.log("assigneeSelected:", assigneeSelected);
        // console.log("assigneeSelectedIndex:", assigneeSelectedIndex);
        // console.log("prioritySelected:", prioritySelected);
        // console.log("prioritySelectedIndex:", prioritySelectedIndex);
    });

    let createTaskValue = $state("");

    /**
     * @param {any} summary The summary of the task to be created.
     */
    function createTask(summary) {
        if (summary === "") {
            return;
        }

        console.log("Creating task with summary:", summary);

        commands.createTask(summary);
        goto(layout_path, { noScroll: true, invalidateAll: true });
    }

    let assignees = $derived(() =>
        data.members.map((member) => ({
            text: member.name,
            image:
                member.avatar === undefined || member.avatar === null
                    ? "https://fomantic-ui.com/images/avatar/small/tom.jpg"
                    : member.avatar,
        })),
    );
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
            <div style="font-size:x-large; font-weight:bold;">Tasks</div>
        </div>
    </div>
    <div class="row">
        <div class="ten wide column">
            <div class="ui fluid action input">
                <input
                    type="text"
                    bind:value={createTaskValue}
                    onkeydown={(e) =>
                        e.key === "Enter" && (createTask(createTaskValue), (createTaskValue = ""))}
                />
                <button
                    class="ui small teal right labeled icon button"
                    onclick={() => (createTask(createTaskValue), (createTaskValue = ""))}
                    onkeydown={(e) =>
                        e.key === "Enter" && (createTask(createTaskValue), (createTaskValue = ""))}
                >
                    <i class="icon fa-solid fa-plus"></i>
                    Create
                </button>
            </div>
        </div>
        <div class="column">
            <div class="ui buttons">
                <button class="ui teal button" title="List view">
                    <i class="fa-solid fa-list"></i>
                </button>
                <button class="ui teal button" title="Kanban view">
                    <i class="fa-solid fa-table-columns"></i>
                </button>
                <button class="ui teal button" title="Timeline view">
                    <i class="fa-solid fa-chart-gantt"></i>
                </button>
            </div>
        </div>
    </div>
    <div class="row">
        <div class="three wide column">
            <DropdownButton
                icon="fa-solid fa-filter"
                text="Whole"
                fluidable
                cancelable
                switchColor
                showItemMark
                bind:selected={openSelected}
                bind:selectedIndex={openSelectedIndex}
                items={openStatus}
            />
        </div>
        <div class="three wide column">
            <DropdownButton
                icon="fa-solid fa-filter"
                text="Status"
                fluidable
                cancelable
                switchColor
                showItemMark
                bind:selected={statusSelected}
                bind:selectedIndex={statusSelectedIndex}
                items={taskStatus}
            />
        </div>
        <div class="three wide column">
            <DropdownSelection
                fluidable
                searchable
                cancelable
                showItemImage
                bind:selected={assigneeSelected}
                bind:selectedIndex={assigneeSelectedIndex}
                items={assignees()}
            />
        </div>

        <div class="three wide column">
            <DropdownSelection
                fluidable
                cancelable
                showItemIcon
                bind:selected={prioritySelected}
                bind:selectedIndex={prioritySelectedIndex}
                items={taskPriority}
            />
        </div>
    </div>
    <div class="row">
        <div class="column">
            <TaskTable
                {openSelected}
                {openSelectedIndex}
                {assigneeSelected}
                assigneeSelectedIndex={assigneeSelectedIndex + 1}
                {prioritySelected}
                {prioritySelectedIndex}
                {statusSelected}
                {statusSelectedIndex}
                tasks={data.tasks}
                members={data.members}
            />
        </div>
    </div>
</div>
{@render children()}
