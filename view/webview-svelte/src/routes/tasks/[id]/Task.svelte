<script lang="ts">
    import { page } from "$app/state";
    import DropdownButton from "$lib/components/DropdownButton.svelte";
    import DropdownSelection from "$lib/components/DropdownSelection.svelte";
    import DropdownMultipleSelection from "$lib/components/DropdownMultipleSelection.svelte";
    import Flyout from "$lib/components/flyout/Flyout.svelte";
    import FlyoutHeader from "$lib/components/flyout/FlyoutHeader.svelte";
    import FlyoutContent from "$lib/components/flyout/FlyoutContent.svelte";
    import Comments from "$lib/components/Comments.svelte";
    import Activities from "$lib/components/Activities.svelte";

    import { taskPriority, taskStatus } from "$lib/common/task";
    import { labels } from "$lib/common/labels";
    import { commands } from "$lib/api";

    let {
        // assignees = [
        //     { text: "Tom", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
        //     { text: "Alice", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
        //     { text: "Bob", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
        // ],

        task = {},
        members = [],
        changed = $bindable(false),
    } = $props();

    let assignees = $derived(() =>
        members.map((member) => ({
            text: member.name,
            image:
                member.avatar === undefined || member.avatar === null
                    ? "https://fomantic-ui.com/images/avatar/small/tom.jpg"
                    : member.avatar,
        })),
    );

    let status = $state({ activeTab: 0 });

    let url = page.url;
    let last_url = url.toString();
    let url_changed = false;

    $effect(() => {
        url = page.url;
        url.toString() !== last_url.toString() && (url_changed = true);
        last_url = url.toString();
    });

    function changeAssignee(selected: boolean, selectedIndex: number) {
        if (!selected) {
            let value = commands.updateTaskColumn(task.id, { assignee: null });
        } else {
            let value = commands.updateTaskColumn(task.id, { assignee: (selectedIndex + 1).toString() });
        }
    }

    function changeStatus(selected: boolean, selectedIndex: number) {
        if (!selected) return;
        commands.updateTaskColumn(task.id, { status: selectedIndex.toString() });
    }

    function changePriority(selected: boolean, selectedIndex: number) {
        if (!selected) return;
        let val = commands.updateTaskColumn(task.id, { priority: selectedIndex.toString() });
        console.log("changePriority called val:", val);
    }

    let summary_changed = false;

    function changeSummary() {
        if (!summary_changed) return;
        commands.updateTaskColumn(task.id, { summary: task.summary });
        summary_changed = false;
    }

    let description_changed = false;

    function changeDescription() {
        if (!description_changed) return;
        commands.updateTaskColumn(task.id, { description: task.description });
        description_changed = false;
    }
</script>

<Flyout visible>
    <FlyoutHeader>
        <!-- <h3 contentEditable class="ui header">{data.summary}</h3> -->
        <div
            class="ui transparent input"
            style="font-size: 1.5rem; font-weight: bold; width: 100%;"
        >
            <textarea
                // type="text"
                rows="1"
                placeholder="Task Summary"
                bind:value={task.summary}
                oninput={() => (summary_changed = true)}
                // onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                onblur={changeSummary}
            >
            </textarea>
        </div>
        <div class="right float column" style="text-align: right; color: gray;">
            Created at: {new Date(parseInt(task.createdAt) * 1000).toLocaleString("zh-CN")}
        </div>
    </FlyoutHeader>
    <FlyoutContent scrollable>
        <form class="ui form">
            <div class="two fields">
                <div class="field">
                    <!-- svelte-ignore a11y_label_has_associated_control -->
                    <label>Assignee</label>
                    <DropdownSelection
                        fluidable
                        searchable
                        cancelable
                        showItemImage
                        selected={task.assignee !== null && task.assignee !== undefined}
                        selectedIndex={parseInt(task.assignee) - 1}
                        items={assignees()}
                        onSelectionChanged={changeAssignee}
                    />
                    <!-- <input type="text" name="shipping[first-name]" placeholder="First Name" /> -->
                </div>
                <div class="field">
                    <!-- svelte-ignore a11y_label_has_associated_control -->
                    <label>Priority</label>
                    <DropdownSelection
                        fluidable
                        searchable
                        showItemIcon
                        selected
                        bind:selectedIndex={task.priority}
                        items={taskPriority}
                        onSelectionChanged={changePriority}
                    />
                    <!-- <input type="text" name="shipping[last-name]" placeholder="Last Name" /> -->
                </div>
            </div>
            <div class="two fields">
                <div class="field">
                    <!-- svelte-ignore a11y_label_has_associated_control -->
                    <label>Due Date</label>
                    <div class="ui calendar" id="standard_calendar">
                        <div class="ui fluid input left icon">
                            <input type="text" placeholder="Date/Time" disabled />
                            <i class="calendar icon"></i>
                        </div>
                    </div>
                </div>
                <div class="field">
                    <!-- svelte-ignore a11y_label_has_associated_control -->
                    <label>Status</label>
                    <DropdownButton
                        icon="fa-solid fa-bullseye"
                        fluidable
                        switchColor
                        // showMark
                        showItemMark
                        selected
                        bind:selectedIndex={task.status}
                        items={taskStatus}
                        onSelectionChanged={changeStatus}
                    />
                </div>
            </div>
            <div class="field">
                <!-- svelte-ignore a11y_label_has_associated_control -->
                <label>Labels</label>
                <DropdownMultipleSelection
                    fluidable
                    searchable
                    switchColor
                    showItemMark
                    items={labels}
                />
                <!-- <input type="text" name="shipping[last-name]" placeholder="Last Name" /> -->
            </div>
            <div class="field">
                <!-- svelte-ignore a11y_label_has_associated_control -->
                <label>Description</label>
                <div class="ui input">
                    <textarea
                        bind:value={task.description}
                        oninput={() => (description_changed = true)}
                        // onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                        onblur={changeDescription}
                    ></textarea>
                    <!-- <i class="search icon"></i> -->
                </div>
            </div>
        </form>

        <div class="right float column" style="text-align: right; color: gray;">
            Updated at: {new Date(parseInt(task.updatedAt) * 1000).toLocaleString("zh-CN")}
        </div>

        <div class="ui top attached tabular menu">
            <span
                class="item {status.activeTab == 0 ? 'active' : ''}"
                role="button"
                tabindex="0"
                onclick={() => (status.activeTab = 0)}
                onkeydown={(e) => e.key === "Enter" && (status.activeTab = 0)}
            >
                Comments
            </span>
            <span
                class="item {status.activeTab == 1 ? 'active' : ''}"
                role="button"
                tabindex="0"
                onclick={() => (status.activeTab = 1)}
                onkeydown={(e) => e.key === "Enter" && (status.activeTab = 1)}
            >
                Actions
            </span>
            <span
                class="item {status.activeTab == 2 ? 'active' : ''}"
                role="button"
                tabindex="0"
                onclick={() => (status.activeTab = 2)}
                onkeydown={(e) => e.key === "Enter" && (status.activeTab = 2)}
            >
                Activities
            </span>
        </div>

        <div
            class="ui bottom attached tab segment {status.activeTab === 0 ? 'active' : ''}"
            data-tab="one"
        >
            <Comments />
        </div>

        <div
            class="ui bottom attached tab segment {status.activeTab === 1 ? 'active' : ''}"
            data-tab="two"
        >
            <div class="ui fluid card">
                <div class="content">
                    <!-- svelte-ignore a11y_missing_attribute -->
                    <img
                        class="right floated mini ui image"
                        src="https://fomantic-ui.com/images/avatar/small/tom.jpg"
                    />
                    <div class="header">Elliot Fu</div>
                    <div class="meta">Friends of Veronika</div>
                    <div class="description">
                        Elliot requested permission to view your contact details
                    </div>
                </div>
                <div class="extra content">
                    <div class="ui two buttons">
                        <div class="ui basic green button">Approve</div>
                        <div class="ui basic red button">Decline</div>
                    </div>
                </div>
            </div>
        </div>

        <div
            class="ui bottom attached tab segment {status.activeTab === 2 ? 'active' : ''}"
            data-tab="two"
        >
            <Activities />
        </div>
    </FlyoutContent>
</Flyout>
