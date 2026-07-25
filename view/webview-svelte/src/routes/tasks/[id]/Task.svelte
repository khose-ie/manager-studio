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

    let url = page.url;
    let last_url = url.toString().substring(0, url.toString().lastIndexOf("/"));

    $effect(() => {
        url = page.url;
        last_url = url.toString().substring(0, url.toString().lastIndexOf("/"));
    });

    let {
        assignees = [
            { text: "Tom", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
            { text: "Alice", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
            { text: "Bob", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
        ],

        data = {},
    } = $props();

    let status = $state({ activeTab: 0 });
</script>

<Flyout visible>
    <FlyoutHeader>
        <h3 class="ui header">{data.summary}</h3>
        <div class="right float column" style="text-align: right; color: gray;">
            Created at: {new Date(data.created_at * 1000).toLocaleString('zh-CN')}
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
                        selected
                        selectedIndex={data.assignee}
                        items={assignees}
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
                        selectedIndex={data.priority}
                        items={taskPriority}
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
                            <input type="text" placeholder="Date/Time" />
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
                        selectedIndex={data.status}
                        items={taskStatus}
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
                    <textarea></textarea>
                    <!-- <i class="search icon"></i> -->
                </div>
            </div>
        </form>

        <div class="right float column" style="text-align: right; color: gray;">
            Updated at: {new Date(data.updated_at * 1000).toLocaleString('zh-CN')}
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
