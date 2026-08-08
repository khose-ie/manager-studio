<script>
    import { taskPriority, taskStatus } from "$lib/common/task";

    let {
        openSelected = false,
        openSelectedIndex = 0,
        assigneeSelected = false,
        assigneeSelectedIndex = 0,
        prioritySelected = false,
        prioritySelectedIndex = 0,
        statusSelected = false,
        statusSelectedIndex = 0,

        openStatus = [
            { text: "Open", color: "primary", min: 0, max: 8 },
            { text: "Closed", color: "grey", min: 8, max: 10 },
        ],
        tasks = [],
        members = [],
    } = $props();

    /**
     * @param {{ status: string; assignee: string | null | undefined; priority: string; }} data
     */
    function filterData(data) {
        // console.log(prioritySelected, prioritySelectedIndex, data.priority)
        // console.log(prioritySelected, prioritySelectedIndex, data.priority)
        console.log(statusSelected, statusSelectedIndex, data.status);
        return (
            (!openSelected ||
                (openStatus[openSelectedIndex].min <= data.status &&
                    data.status < openStatus[openSelectedIndex].max)) &&
            (!assigneeSelected ||
                (data.assignee !== null &&
                    data.assignee !== undefined &&
                    parseInt(data.assignee) === assigneeSelectedIndex)) &&
            (!prioritySelected || parseInt(data.priority) === prioritySelectedIndex) &&
            (!statusSelected || parseInt(data.status) === statusSelectedIndex)
        );
    }

    /**
     * @param {number} databaseId
     */
    function databaseId_to_arrayIndex(databaseId) {
        return databaseId - 1 <= 0 ? 0 : databaseId - 1;
    }
</script>

<table class="ui selectable very compact celled table">
    <thead>
        <tr>
            <th>ID</th>
            <th>Summary</th>
            <th>Assignee</th>
            <th>Priority</th>
            <th>Status</th>
            <th>Created at</th>
            <th>Updated at</th>
        </tr>
    </thead>
    <tbody>
        {#each tasks as task}
            {#if filterData(task)}
                <tr class={task.status === 6 ? "negative" : task.status === 4 ? "positive" : ""}>
                    <td>{task.id}</td>
                    <td>
                        <a class="ui text" href="/tasks/{task.id}" data-sveltekit-noscroll>
                            {task.summary}
                        </a>
                    </td>
                    <td>
                        {#if task.assignee !== null && task.assignee !== undefined}
                            <span class="ui image label">
                                <img
                                    src={members[databaseId_to_arrayIndex(parseInt(task.assignee))]
                                        .avatar ??
                                        "https://fomantic-ui.com/images/avatar/small/tom.jpg"}
                                    alt={members[databaseId_to_arrayIndex(parseInt(task.assignee))]
                                        .name}
                                />
                                {members[databaseId_to_arrayIndex(parseInt(task.assignee))].name}
                                <!-- {task.assignee} -->
                                <!-- <div class="detail">Friend</div> -->
                            </span>
                        {/if}
                    </td>
                    <td>
                        <i
                            class="{taskPriority[task.priority].icon} circular label"
                            style="color: {taskPriority[task.priority].color}"
                        ></i>
                        {taskPriority[task.priority].text}
                    </td>
                    <td>
                        <div
                            class="ui small {taskStatus[parseInt(task.status)]
                                .color} empty circular label"
                        ></div>
                        &nbsp;
                        {taskStatus[parseInt(task.status)].text}
                    </td>
                    <td>{new Date(parseInt(task.createdAt) * 1000).toLocaleDateString("zh-CN")}</td>
                    <td>{new Date(parseInt(task.updatedAt) * 1000).toLocaleDateString("zh-CN")}</td>
                </tr>
            {/if}
        {/each}
    </tbody>
</table>
