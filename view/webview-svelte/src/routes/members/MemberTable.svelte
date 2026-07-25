<script>
    let { members = [] } = $props();
</script>

<table class="ui selectable very compact celled table">
    <thead>
        <tr>
            <th>ID</th>
            <th>Name</th>
            <th>Role</th>
            <th>Avatar</th>
            <th>Active</th>
            <th>Active due to</th>
            <th>Created at</th>
            <th>Updated at</th>
        </tr>
    </thead>
    <tbody>
        {#each members as member}
            <tr class={member.status === 6 ? "negative" : member.status === 4 ? "positive" : ""}>
                <!-- ID -->
                <td>{member.id}</td>

                <!-- Name -->
                <td>
                    <!-- <a class="ui text" href="/members/{member.id}" data-sveltekit-noscroll> -->
                    {member.name}
                    <!-- </a> -->
                </td>

                <!-- Role -->
                <td>{member.role !== null && member.role !== undefined ? member.role : ""}</td>

                <!-- Avatar -->
                <td>
                    <span class="ui image label">
                        <img
                            src="https://fomantic-ui.com/images/avatar/small/veronika.jpg"
                            alt={member.name}
                        />
                        {member.name}
                    </span>
                </td>

                <!-- Active -->
                <td>
                    {member.active ? "Yes" : "No"}
                </td>

                <!-- Active due to -->
                <td>
                    {member.active_due_date !== null && member.active_due_date !== undefined
                        ? new Date(member.active_due_date * 1000).toLocaleDateString("zh-CN")
                        : ""}
                </td>

                <!-- Created at -->
                <td>{new Date(member.created_at * 1000).toLocaleDateString("zh-CN")}</td>

                <!-- Updated at -->
                <td>{new Date(member.updated_at * 1000).toLocaleDateString("zh-CN")}</td>
            </tr>
        {/each}
    </tbody>
</table>
