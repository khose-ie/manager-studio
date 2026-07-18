<script>
    import { page } from "$app/state";
    import { goto } from "$app/navigation";
    import { fade, fly } from "svelte/transition";
    // import Topic from "./Topic.sveltea";
    import DropdownButton from "../../lib/components/DropdownButton.svelte";

    let {
        filter = {
            status: [],
        },
        datas = [
            {
                id: 1,
                summary: "Topic 1############",
                status: 0,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 2,
                summary: "Topic 2############",
                status: 1,
                priority: "High",
                assignee: "Alice",
                createTime: "2024-06-03",
                updateTime: "2024-06-04",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
            {
                id: 3,
                summary: "Topic 3############",
                status: 2,
                priority: "Critical",
                assignee: "Tom",
                createTime: "2024-06-01",
                updateTime: "2024-06-02",
            },
        ],
    } = $props();

    const url = page.url.toString();

    let keydownEvent = { masked: false };

    function initKeydownEvent() {
        keydownEvent.masked = false;
    }

    function setKeydownEventMasked() {
        keydownEvent.masked = true;
    }

    /**
     * @brief Represents the click event state for the selection button.
     * It keeps track of whether a click occurred inside the component and whether the menu should remain visible.
     */
    let clickEvent = { clickedInside: false, keepMenuVisible: false };

    /**
     * @brief Initializes the click event state to its default values.
     * This function resets the `clickedInside` and `keepMenuVisible` properties to `false`, indicating that no click has occurred inside the component and the menu should not remain visible.
     */
    function initializeClickEvent() {
        clickEvent.clickedInside = false;
        clickEvent.keepMenuVisible = false;
    }

    /**
     * @brief Sets the click event state to indicate that a click occurred inside the component.
     * This function sets the `clickedInside` property of the `clickEvent` object to `true`, indicating that a click event happened within the component.
     */
    function setClickEventInside() {
        clickEvent.clickedInside = true;
    }

    /**
     * @brief Sets the click event state to indicate that a click occurred inside the component and the menu should remain visible.
     * This function sets both the `clickedInside` and `keepMenuVisible` properties of the `clickEvent` object to `true`, indicating that a click event happened within the component and the menu should stay visible.
     */
    function setClickEventKeepMenuVisible() {
        clickEvent.clickedInside = true;
        clickEvent.keepMenuVisible = true;
    }

    function clickedInsideContent() {
        return clickEvent.clickedInside && clickEvent.keepMenuVisible;
    }

    let activeId = $derived(page.url.searchParams.get("id"));
    $effect(() => (activeId ? setKeydownEventMasked() : initKeydownEvent()));
</script>

<!-- This section handles global click events on the body element.
     It checks if a click occurred outside the component and disables the menu visibility if necessary.
     It also initializes the click event state after each click on the body. -->
<svelte:body
    onclick={() => {
        // clickEvent.clickedInside == false && goto(url);
        // initializeClickEvent();
    }}
/>

<!-- This section handles global keydown events on the window object.
     It listens for the "Escape" key and disables the menu visibility when the key is pressed. -->
<!-- <svelte:window onkeydown={(e) => e.key === "Escape" && goto(url, {noScroll: true})} /> -->

<table class="ui selectable very compact celled table">
    <thead>
        <tr>
            <th>ID</th>
            <th>Summary</th>
            <th>Status</th>
            <th>Priority</th>
            <th>Assignee</th>
            <th>Create Time</th>
            <th>Update Time</th>
        </tr>
    </thead>
    <tbody>
        {#each datas as data}
            <tr
                class={data.status === "Blocked"
                    ? "negative"
                    : data.status === "In Progress"
                      ? "positive"
                      : ""}
            >
                <td>{data.id}</td>
                <td
                    ><a class="ui text" href="/topics/{data.id}" data-sveltekit-noscroll
                        >{data.summary}</a
                    ></td
                >
                <td>{data.status}</td>
                <td>{data.priority}</td>
                <td>{data.assignee}</td>
                <td>{data.createTime}</td>
                <td>{data.updateTime}</td>
            </tr>
        {/each}
    </tbody>
</table>
