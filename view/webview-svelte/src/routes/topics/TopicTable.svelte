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

    let activeId = $derived(page.url.searchParams.get("id"));
    $effect(() => (activeId ? setKeydownEventMasked() : initKeydownEvent()));
</script>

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
