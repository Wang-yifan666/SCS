<script lang="ts">
	import { onMount } from 'svelte';
	import type { Profile } from '../../../lib/api/auth';
	import {
		listPeople,
		listRights,
		setRight,
		type Person,
		type ResourceType,
		type Right
	} from '../../../lib/api/admin';
	import { errorMessage as describeError } from '../../../lib/api/client';
	import { STATE_LABELS } from '../../../lib/auth/roles';
	import { loadStaffSession, redirectOnAuthFailure } from '../../../lib/staff/session';
	import StaffShell from '../../../lib/components/StaffShell.svelte';

	const resources: ReadonlyArray<{ value: ResourceType; label: string }> = [
		{ value: 'STU', label: '学生' },
		{ value: 'TEA', label: '教师' },
		{ value: 'ADV', label: '辅导员' },
		{ value: 'COURSE', label: '课程' }
	];

	const RESOURCE_LABELS: Record<ResourceType, string> = {
		STU: '学生',
		TEA: '教师',
		ADV: '辅导员',
		COURSE: '课程'
	};

	const fieldClass =
		'h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70';
	const labelClass = 'mb-1.5 block text-xs font-medium text-muted';
	const primaryButtonClass =
		'inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:bg-line/40 disabled:text-muted disabled:opacity-100';
	const badgeOn =
		'inline-flex rounded-md border border-success/30 bg-success/10 px-1.5 py-0.5 text-[10px] font-medium text-success';
	const badgeOff =
		'inline-flex rounded-md border border-line/60 bg-midnight/40 px-1.5 py-0.5 text-[10px] text-muted';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let notice = $state('');
	let error = $state('');

	let admins = $state<Person[]>([]);
	let rights = $state<Right[]>([]);

	let selectedAdmin = $state('');
	let selectedResource = $state<ResourceType>('STU');
	let canAdd = $state(false);
	let canEdit = $state(false);
	let canDel = $state(false);
	let saving = $state(false);

	const assignableAdmins = $derived(admins.filter((item) => item.state === 'ACTIVE'));
	const matrixRows = $derived.by(() => {
		const rows: Array<{ uid: string; person: Person | null }> = [];
		for (const person of admins) rows.push({ uid: person.uid, person });
		for (const right of rights) {
			if (!rows.some((row) => row.uid === right.admin_id)) {
				rows.push({ uid: right.admin_id, person: null });
			}
		}
		return rows
			.map((row) => ({
				uid: row.uid,
				person: row.person,
				cells: resources.map((resource) => {
					const right = rights.find(
						(item) => item.admin_id === row.uid && item.resource_type === resource.value
					);
					return {
						resource,
						add: right?.can_add ?? false,
						edit: right?.can_edit ?? false,
						del: right?.can_del ?? false
					};
				})
			}))
			.sort((a, b) => a.uid.localeCompare(b.uid));
	});

	// 切换管理员或资源类型时，把复选框同步为当前已保存的权限位。
	$effect(() => {
		const row = rights.find(
			(item) => item.admin_id === selectedAdmin && item.resource_type === selectedResource
		);
		canAdd = row?.can_add ?? false;
		canEdit = row?.can_edit ?? false;
		canDel = row?.can_del ?? false;
	});

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';
		booting = true;

		try {
			const session = await loadStaffSession('ADM');
			if (!session) return;
			user = session.user;
			token = session.token;
			const [peopleData, rightData] = await Promise.all([
				listPeople(token, { kind: 'ADM', page_size: 100 }),
				listRights(token)
			]);
			admins = peopleData.items;
			rights = rightData;
			const activeAdmins = peopleData.items.filter((item) => item.state === 'ACTIVE');
			selectedAdmin =
				activeAdmins.find((item) => item.uid !== session.user.uid)?.uid ??
				activeAdmins[0]?.uid ??
				'';
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载权限管理，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	function clearMessages() {
		notice = '';
		error = '';
	}

	function adminLabel(uid: string): string {
		const person = admins.find((item) => item.uid === uid);
		return person ? `${person.uid} · ${person.full_name}` : uid;
	}

	async function handleSave(event: SubmitEvent) {
		event.preventDefault();
		if (saving) return;
		notice = '';
		error = '';

		if (!selectedAdmin) {
			error = '请选择授权对象。';
			return;
		}
		if (!selectedResource) {
			error = '请选择资源类型。';
			return;
		}
		if (user && selectedAdmin === user.uid) return;

		const targetAdmin = selectedAdmin;
		const targetResource = selectedResource;
		saving = true;

		try {
			const saved = await setRight(token, targetAdmin, targetResource, {
				can_add: canAdd,
				can_edit: canEdit,
				can_del: canDel
			});
			notice = `已更新 ${adminLabel(saved.admin_id)} 的「${RESOURCE_LABELS[saved.resource_type]}」权限。`;
			try {
				rights = await listRights(token);
			} catch (cause) {
				if (await redirectOnAuthFailure(cause)) return;
				error = describeError(cause, '权限已保存，但刷新权限列表失败，请稍后重试。');
			}
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存权限失败，请稍后重试。');
		} finally {
			saving = false;
		}
	}
</script>

<svelte:head>
	<title>权限管理 · SCS Student Course System</title>
	<meta name="description" content="管理员查看权限矩阵，并为其他管理员分配人员与课程管理权限。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载权限管理…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Admin rights</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载权限管理</h1>
			<p role="alert" class="mt-3 text-sm leading-6 text-danger">{bootError}</p>
			<button
				type="button"
				onclick={() => void boot()}
				class="mt-6 inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
			>
				重试
			</button>
		</div>
	</main>
{:else if user}
	<StaffShell {user} active="rights">
		<header>
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Admin rights</p>
			<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
				权限管理
			</h1>
			<p class="mt-3 max-w-2xl text-sm leading-6 text-muted sm:text-[15px]">
				查看各管理员在人员与课程资源上的权限，并为其他管理员设置新增、编辑、删除权限。
			</p>
		</header>

		{#if notice}
			<div
				role="status"
				class="mt-5 rounded-2xl border border-success/30 bg-success/10 px-4 py-3 text-sm text-success"
			>
				{notice}
			</div>
		{/if}
		{#if error}
			<div
				role="alert"
				class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm leading-6 text-danger"
			>
				{error}
			</div>
		{/if}

		<div class="mt-6 grid items-start gap-6 xl:grid-cols-[minmax(320px,380px)_minmax(0,1fr)]">
			<section
				aria-labelledby="rights-form-heading"
				class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
			>
				<h2 id="rights-form-heading" class="text-base font-semibold text-foreground">权限设置</h2>

				<form
					class="mt-5 space-y-4"
					aria-label="权限设置表单"
					aria-busy={saving}
					novalidate
					onsubmit={handleSave}
				>
					<div>
						<label for="rights-admin" class={labelClass}>授权对象</label>
						<select
							id="rights-admin"
							name="admin_id"
							bind:value={selectedAdmin}
							onchange={clearMessages}
							disabled={saving || assignableAdmins.length === 0}
							class={fieldClass}
						>
							{#if assignableAdmins.length === 0}
								<option value="">没有可授权的管理员</option>
							{:else}
								{#each assignableAdmins as admin (admin.uid)}
									<option value={admin.uid}>
										{admin.uid} · {admin.full_name}{admin.uid === user.uid ? '（当前登录）' : ''}
									</option>
								{/each}
							{/if}
						</select>
						{#if assignableAdmins.length === 0}
							<p class="mt-1.5 text-[11px] leading-5 text-muted">
								仅正常状态的管理员可以被授权，请先确认管理员账号状态。
							</p>
						{/if}
					</div>

					<div>
						<label for="rights-resource" class={labelClass}>资源类型</label>
						<select
							id="rights-resource"
							name="resource_type"
							bind:value={selectedResource}
							onchange={clearMessages}
							disabled={saving}
							class={fieldClass}
						>
							{#each resources as resource (resource.value)}
								<option value={resource.value}>
									{resource.label}（{resource.value}）
								</option>
							{/each}
						</select>
					</div>

					<fieldset class="rounded-2xl border border-line/70 bg-midnight/30 p-3.5">
						<legend class="px-1 text-xs font-medium text-muted">权限位</legend>
						<div class="grid gap-2 sm:grid-cols-3">
							<label
								for="rights-can-add"
								class="flex items-center gap-2 rounded-xl border border-line/60 bg-midnight/40 px-3 py-2.5 text-sm text-foreground has-checked:border-accent/40 has-checked:bg-accent/10"
							>
								<input
									id="rights-can-add"
									name="can_add"
									type="checkbox"
									bind:checked={canAdd}
									disabled={saving}
									class="h-4 w-4 accent-primary"
								/>
								可新增
							</label>
							<label
								for="rights-can-edit"
								class="flex items-center gap-2 rounded-xl border border-line/60 bg-midnight/40 px-3 py-2.5 text-sm text-foreground has-checked:border-accent/40 has-checked:bg-accent/10"
							>
								<input
									id="rights-can-edit"
									name="can_edit"
									type="checkbox"
									bind:checked={canEdit}
									disabled={saving}
									class="h-4 w-4 accent-primary"
								/>
								可编辑
							</label>
							<label
								for="rights-can-del"
								class="flex items-center gap-2 rounded-xl border border-line/60 bg-midnight/40 px-3 py-2.5 text-sm text-foreground has-checked:border-accent/40 has-checked:bg-accent/10"
							>
								<input
									id="rights-can-del"
									name="can_del"
									type="checkbox"
									bind:checked={canDel}
									disabled={saving}
									class="h-4 w-4 accent-primary"
								/>
								可删除
							</label>
						</div>
					</fieldset>

					<button
						type="submit"
						disabled={saving || assignableAdmins.length === 0 || selectedAdmin === user.uid}
						class={primaryButtonClass}
					>
						{#if saving}
							<span
								class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
								aria-hidden="true"
							></span>
							正在保存…
						{:else}
							保存权限
						{/if}
					</button>
				</form>
			</section>

			<section
				aria-labelledby="rights-matrix-heading"
				class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
			>
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div>
						<h2 id="rights-matrix-heading" class="text-base font-semibold text-foreground">
							权限矩阵
						</h2>
						<p class="mt-1 text-xs leading-5 text-muted">
							每格依次显示新增、编辑、删除权限；✓ 表示已授权，— 表示未授权或未设置。
						</p>
					</div>
					<p class="text-xs text-muted">共 {matrixRows.length} 位管理员</p>
				</div>

				{#if matrixRows.length === 0}
					<p
						class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
					>
						暂无管理员账号。
					</p>
				{:else}
					<div class="mt-4 overflow-x-auto">
						<table class="w-full min-w-[720px] text-left text-sm">
							<caption class="sr-only">
								管理员权限矩阵，按管理员与资源类型展示新增、编辑、删除权限
							</caption>
							<thead class="text-[11px] tracking-wide text-muted uppercase">
								<tr>
									<th scope="col" class="pr-4 pb-2 font-medium">管理员</th>
									{#each resources as resource (resource.value)}
										<th scope="col" class="pr-4 pb-2 font-medium">
											{resource.label}（{resource.value}）
										</th>
									{/each}
								</tr>
							</thead>
							<tbody>
								{#each matrixRows as row (row.uid)}
									<tr class="border-t border-line/60 align-top">
										<td class="py-3 pr-4">
											<div class="flex flex-wrap items-center gap-2">
												<span class="font-mono text-xs text-foreground">{row.uid}</span>
												{#if row.uid === user.uid}
													<span
														class="inline-flex rounded-full border border-accent/30 bg-accent/10 px-2 py-0.5 text-[10px] font-medium text-accent"
													>
														当前登录
													</span>
												{/if}
											</div>
											<p class="mt-1 text-xs text-muted">
												{row.person ? row.person.full_name : '—'}
											</p>
											{#if row.person}
												<span
													class="mt-1 inline-flex rounded-full border px-2 py-0.5 text-[10px] font-medium {row
														.person.state === 'ACTIVE'
														? 'border-success/30 bg-success/10 text-success'
														: 'border-line bg-midnight/60 text-muted'}"
												>
													{STATE_LABELS[row.person.state]}
												</span>
											{/if}
										</td>
										{#each row.cells as cell (cell.resource.value)}
											<td class="py-3 pr-4">
												<div
													class="flex flex-wrap gap-1"
													aria-label={`${row.uid} ${cell.resource.label}：新增${
														cell.add ? '是' : '否'
													}，编辑${cell.edit ? '是' : '否'}，删除${cell.del ? '是' : '否'}`}
												>
													<span class={cell.add ? badgeOn : badgeOff}>
														增{cell.add ? '✓' : '—'}
													</span>
													<span class={cell.edit ? badgeOn : badgeOff}>
														改{cell.edit ? '✓' : '—'}
													</span>
													<span class={cell.del ? badgeOn : badgeOff}>
														删{cell.del ? '✓' : '—'}
													</span>
												</div>
											</td>
										{/each}
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</section>
		</div>
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
