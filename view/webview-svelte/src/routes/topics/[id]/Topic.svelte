<script>
    import { page } from "$app/state";
    import { goto } from "$app/navigation";
    import { fade, fly } from "svelte/transition";
    import { ClickEvent } from "$lib/events/clickEvent.js";
    import DropdownButton from "$lib/components/DropdownButton.svelte";
    import DropdownSelection from "$lib/components/DropdownSelection.svelte";
    import DropdownMultipleSelection from "$lib/components/DropdownMultipleSelection.svelte";
    import TopicTab from "./TopicTab.svelte";

    const url = page.url.toString().substring(0, page.url.toString().lastIndexOf("?"));

    let clickEvent = new ClickEvent();

    let {
        assignees = [
            { text: "Tom", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
            { text: "Alice", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
            { text: "Bob", image: "https://fomantic-ui.com/images/avatar/small/tom.jpg" },
        ],

        priorities = [
            { text: "Critical", color: "red", icon: "fa-solid fa-angles-up" },
            { text: "High", color: "red", icon: "fa-solid fa-angle-up" },
            { text: "Medium", color: "orange", icon: "fa-solid fa-bars" },
            { text: "Low", color: "green", icon: "fa-solid fa-angle-down" },
            { text: "Backlog", color: "green", icon: "fa-solid fa-angles-down" },
        ],

        statuses = [
            { text: "New", color: "gray" },
            { text: "Not Ready", color: "orange" },
            { text: "To do", color: "pink" },
            { text: "In Progress", color: "blue" },
            { text: "Blocked", color: "red" },
            { text: "Done", color: "green" },
            { text: "Canceled", color: "black" },
        ],

        labels = [
            { text: "ui/ux", color: "blue" },
            { text: "core", color: "red" },
            { text: "issue", color: "orange" },
            { text: "watch", color: "red" },
        ],

        data = {
            id: 1,
            summary: "Topic 1############",
            status: 1,
            priority: 0,
            assignee: 2,
            createTime: "2024-06-01",
            updateTime: "2024-06-02",
        },
    } = $props();
</script>

<div
    class="ui five wide flyout right overlay visible"
    style="min-width: 500px;"
    transition:fly={{ x: 200 }}
    role="button"
    tabindex="0"
    onclick={() => {
        clickEvent.setClickedInside();
        clickEvent.setSkipReaction(true);
    }}
    onkeydown={(e) =>
        e.key === "Enter" && (clickEvent.setClickedInside(), clickEvent.setSkipReaction(true))}
>
    <div class="header">
        <h3 class="ui header">{data.summary}</h3>
        <div class="right float column" style="text-align: right; color: gray; font-style: italic">
            Created at: {data.createTime}
        </div>
    </div>

    <div class="scrolling content">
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
                        items={priorities}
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
                        items={statuses}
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

        <div class="right float column" style="text-align: right; color: gray; font-style: italic">
            Updated at: {data.updateTime}
        </div>

        <TopicTab/>
    </div>
</div>
