<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { AccountState, Profile, Role } from '../../../lib/api/auth';
	import {
		approveRegistration,
		createPerson,
		disablePerson,
		listCohorts,
		listPeople,
		rejectRegistration,
		resetPersonPassword,
		updatePerson,
		type Cohort,
		type Person,
		type PersonKind
	} from '../../../lib/api/admin';
	import { errorMessage as describeError } from '../../../lib/api/client';
	import {
		initialPasswordFor,
		ROLE_FILTERS,
		ROLE_LABELS,
		STATE_FILTERS,
		STATE_LABELS
	} from '../../../lib/auth/roles';
	import { clearSession } from '../../../lib/auth/session';
	import { loadStaffSession, redirectOnAuthFailure } from '../../../lib/staff/session';
	import StaffShell from '../../../lib/components/StaffShell.svelte';

	type FilterState = '' | AccountState;
	type FilterKind = '' | Role;
	type PersonAction = 'approve' | 'reject' | 'reset' | 'disable';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let listLoading = $state(false);
	let listError = $state('');
	let people = $state<Person[]>([]);
	let total = $state(0);
	let stateFilter = $state<FilterState>('');
	let kindFilter = $state<FilterKind>('');
	let query = $state('');
	let notice = $state('');
	let error = $state('');
	let actionUid = $state('');
	let creating = $state(false);
	let newUid = $state('');
	let newName = $state('');
	let newKind = $state<PersonKind>('TEA');
	let newCid = $state('');
	let cohorts = $state<Cohort[]>([]);
	let cohortsLoading = $state(false);
	let cohortsError = $state('');

	// 宽屏下页面内容固定在导航栏下方，只有人员列表区域独立滚动。
	let fillTop = $state<number | null>(null);

	// 人员资料编辑弹窗状态。
	let editDialog = $state<HTMLDialogElement | null>(null);
	let editNameInput = $state<HTMLInputElement | null>(null);
	let editingPerson = $state<Person | null>(null);
	let editName = $state('');
	let editCid = $state('');
	let editSaving = $state(false);
	let editError = $state('');

	onMount(() => {
		void boot();
	});

	$effect(() => {
		if (!user) return;
		const syncFillTop = () => {
			const nav = document.querySelector('nav[aria-label="角色工作台导航"]');
			if (nav) fillTop = Math.round(nav.getBoundingClientRect().bottom);
		};
		syncFillTop();
		window.addEventListener('resize', syncFillTop);
		return () => window.removeEventListener('resize', syncFillTop);
	});

	function stateBadgeClass(state: AccountState): string {
		switch (state) {
			case 'PENDING':
				return 'border-accent/30 bg-accent/10 text-accent';
			case 'ACTIVE':
				return 'border-success/30 bg-success/10 text-success';
			case 'REJECTED':
				return 'border-danger/30 bg-danger/10 text-danger';
			default:
				return 'border-line bg-midnight/60 text-muted';
		}
	}

	function cohortName(cid: string | null): string {
		if (!cid) return '';
		return cohorts.find((item) => item.cid === cid)?.cname ?? '';
	}

	async function boot() {
		bootError = '';
		listError = '';
		booting = true;

		try {
			const session = await loadStaffSession('ADM');
			if (!session) return;
			user = session.user;
			token = session.token;
			await Promise.all([loadPeople(), loadCohorts()]);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载人员管理，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function loadCohorts() {
		cohortsLoading = true;
		cohortsError = '';

		try {
			cohorts = await listCohorts(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			cohortsError = describeError(cause, '加载行政班列表失败，请稍后重试。');
		} finally {
			cohortsLoading = false;
		}
	}

	async function loadPeople() {
		listLoading = true;
		listError = '';

		try {
			const data = await listPeople(token, {
				page: 1,
				page_size: 100,
				kind: kindFilter,
				state: stateFilter,
				q: query.trim()
			});
			people = data.items;
			total = data.total;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			listError = describeError(cause, '加载人员列表失败，请稍后重试。');
		} finally {
			listLoading = false;
		}
	}

	function handleSearch(event: SubmitEvent) {
		event.preventDefault();
		notice = '';
		error = '';
		void loadPeople();
	}

	function clearFilters() {
		stateFilter = '';
		kindFilter = '';
		query = '';
		notice = '';
		error = '';
		void loadPeople();
	}

	async function handleCreate(event: SubmitEvent) {
		event.preventDefault();
		if (creating) return;

		notice = '';
		error = '';

		const uid = newUid.trim();
		const fullName = newName.trim();
		const cid = newCid.trim();

		if (!uid) {
			error = '请输入账号。';
			return;
		}
		if (!/^[A-Za-z0-9_-]{1,20}$/.test(uid)) {
			error = '账号需为 1–20 位字母、数字、下划线或短横线。';
			return;
		}
		if (!fullName) {
			error = '请输入姓名。';
			return;
		}
		if ([...fullName].length > 40) {
			error = '姓名不能超过 40 个字符。';
			return;
		}
		if (newKind === 'STU' && !cid) {
			error = '请选择行政班。';
			return;
		}

		creating = true;

		try {
			const person = await createPerson(token, {
				uid,
				full_name: fullName,
				kind: newKind,
				...(newKind === 'STU' ? { cid } : {})
			});
			notice = `已创建 ${person.uid}（${ROLE_LABELS[person.kind]}），状态为待审核。初始密码：${initialPasswordFor(person.uid)}；审核通过后首次登录需改密。`;
			query = person.uid;
			stateFilter = '';
			kindFilter = '';
			newUid = '';
			newName = '';
			newCid = '';
			await loadPeople();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '新建人员失败，请稍后重试。');
		} finally {
			creating = false;
		}
	}

	async function runAction(uid: string, action: PersonAction) {
		if (actionUid || creating || editingPerson) return;

		notice = '';
		error = '';

		if (action === 'reset' || action === 'disable') {
			const message =
				action === 'reset'
					? `确定将 ${uid} 的密码重置为默认初始密码 ${initialPasswordFor(uid)} 吗？重置后该账号下一次请求需要先改密。`
					: `确定停用账号 ${uid} 吗？停用后该账号不能登录。`;
			if (!window.confirm(message)) return;
		}

		actionUid = uid;

		try {
			let person: Person;

			if (action === 'approve') person = await approveRegistration(token, uid);
			else if (action === 'reject') person = await rejectRegistration(token, uid);
			else if (action === 'reset') person = await resetPersonPassword(token, uid);
			else person = await disablePerson(token, uid);

			if (action === 'approve') {
				notice = `已通过 ${person.uid} 的审核，账号状态为${STATE_LABELS[person.state]}。`;
			} else if (action === 'reject') {
				notice = `已驳回 ${person.uid} 的申请。`;
			} else if (action === 'reset') {
				notice = `已将 ${person.uid} 的密码重置为 ${initialPasswordFor(person.uid)}，下一次登录必须改密。`;
			} else {
				notice = `已停用 ${person.uid}。`;
			}

			await loadPeople();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '操作失败，请稍后重试。');
		} finally {
			actionUid = '';
		}
	}

	async function openEdit(person: Person) {
		if (person.kind === 'ADM') return;
		notice = '';
		error = '';
		editError = '';
		editingPerson = person;
		editName = person.full_name;
		editCid = person.cid ?? '';
		await tick();
		if (editDialog && !editDialog.open) {
			editDialog.showModal();
			editNameInput?.focus();
			editNameInput?.select();
		}
	}

	function handleEditCancel(event: Event) {
		if (editSaving) event.preventDefault();
	}

	function handleEditClose() {
		if (!editSaving) {
			editingPerson = null;
			editError = '';
		}
	}

	function handleDialogClick(event: MouseEvent) {
		if (editSaving) return;
		if (event.target === editDialog) editDialog?.close();
	}

	async function handleEditSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (!editingPerson || editSaving) return;

		editError = '';
		const name = editName.trim();

		if (!name) {
			editError = '请输入姓名。';
			return;
		}
		if ([...name].length > 40) {
			editError = '姓名不能超过 40 个字符。';
			return;
		}
		if (editingPerson.kind === 'STU' && !editCid) {
			editError = '请选择行政班。';
			return;
		}

		const target = editingPerson;
		const payload = target.kind === 'STU' ? { full_name: name, cid: editCid } : { full_name: name };

		editSaving = true;

		try {
			const updated = await updatePerson(token, target.uid, payload);
			await loadPeople();
			editingPerson = null;
			notice = `已更新 ${updated.uid} 的资料。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			editError = describeError(cause, '保存人员资料失败，请稍后重试。');
		} finally {
			editSaving = false;
		}
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

<svelte:head>
	<title>人员管理 · SCS Student Course System</title>
	<meta name="description" content="管理员新建人员、编辑资料、审核申请、重置初始密码和停用账号。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载人员管理…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 text-center">
			<p role="alert" class="text-sm leading-6 text-danger">{bootError}</p>
			<div class="mt-5 flex flex-wrap items-center justify-center gap-3">
				<button
					type="button"
					onclick={() => void boot()}
					class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
				>
					重试
				</button>
				<button
					type="button"
					onclick={signOut}
					class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
				>
					返回登录
				</button>
			</div>
		</div>
	</main>
{:else if user}
	<StaffShell {user} active="people">
		<div
			class="xl:fixed xl:top-[7.375rem] xl:right-0 xl:bottom-0 xl:left-0"
			style={fillTop !== null ? `top: ${fillTop}px` : undefined}
		>
			<div
				class="mx-auto flex w-full flex-col xl:h-full xl:min-h-0 xl:max-w-[1680px] xl:px-10 xl:py-5"
			>
				<div class="shrink-0">
					<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
						Admin workspace
					</p>
					<h1 class="mt-3 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
						人员管理
					</h1>
					<p class="mt-3 max-w-2xl text-sm leading-6 text-muted">
						新建人员会自动写入默认初始密码；可编辑非管理员账号的姓名，并为学生调整行政班。
					</p>
				</div>

				{#if notice || error}
					<div
						class="pointer-events-none fixed bottom-4 left-1/2 z-50 w-full max-w-xl -translate-x-1/2 px-4 sm:bottom-6 xl:top-32 xl:right-8 xl:bottom-auto xl:left-auto xl:translate-x-0 xl:px-0"
					>
						<div class="pointer-events-auto space-y-2">
							{#if notice}
								<p
									role="status"
									class="rounded-xl border border-success/30 bg-surface/95 px-4 py-3 text-sm leading-6 text-success shadow-[var(--shadow-panel)] backdrop-blur"
								>
									{notice}
								</p>
							{/if}
							{#if error}
								<p
									role="alert"
									class="rounded-xl border border-danger/30 bg-surface/95 px-4 py-3 text-sm leading-6 text-danger shadow-[var(--shadow-panel)] backdrop-blur"
								>
									{error}
								</p>
							{/if}
						</div>
					</div>
				{/if}

				<div
					class="mt-5 grid items-start gap-6 xl:min-h-0 xl:flex-1 xl:grid-cols-[360px_minmax(0,1fr)] xl:items-stretch"
				>
					<section
						aria-labelledby="create-person-heading"
						class="rounded-3xl border border-line bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6 xl:min-h-0 xl:overflow-y-auto"
					>
						<h2 id="create-person-heading" class="text-lg font-semibold text-foreground">
							新建人员
						</h2>

						<form
							class="mt-5 space-y-4"
							aria-busy={creating}
							method="post"
							novalidate
							onsubmit={handleCreate}
						>
							<div>
								<label for="new-uid" class="mb-1.5 block text-xs font-medium text-muted">
									账号
								</label>
								<input
									id="new-uid"
									name="uid"
									type="text"
									bind:value={newUid}
									disabled={creating}
									autocomplete="off"
									autocapitalize="none"
									spellcheck="false"
									placeholder="例如 T2026"
									class="h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
								/>
								<p class="mt-1.5 text-[11px] leading-5 text-muted">
									1–20 位字母、数字、下划线或短横线；<br />
									新账号初始密码为 <code class="font-mono text-foreground">STGU@账号</code>。
								</p>
							</div>

							<div>
								<label for="new-name" class="mb-1.5 block text-xs font-medium text-muted">
									姓名
								</label>
								<input
									id="new-name"
									name="full_name"
									type="text"
									bind:value={newName}
									disabled={creating}
									autocomplete="off"
									placeholder="请输入姓名"
									class="h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
								/>
							</div>

							<div>
								<label for="new-kind" class="mb-1.5 block text-xs font-medium text-muted">
									人员类型
								</label>
								<select
									id="new-kind"
									name="kind"
									bind:value={newKind}
									disabled={creating}
									class="h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
								>
									{#each ROLE_FILTERS.filter((role) => role.value !== 'ADM') as role (role.value)}
										<option value={role.value}>{role.label}</option>
									{/each}
								</select>
							</div>

							{#if newKind === 'STU'}
								<div>
									<label for="new-cid" class="mb-1.5 block text-xs font-medium text-muted">
										行政班
									</label>
									<select
										id="new-cid"
										name="cid"
										bind:value={newCid}
										disabled={creating || cohortsLoading || Boolean(cohortsError)}
										class="h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
									>
										<option value="">
											{cohortsLoading ? '正在加载行政班…' : '请选择行政班'}
										</option>
										{#each cohorts as cohort (cohort.cid)}
											<option value={cohort.cid}>{cohort.cid} · {cohort.cname}</option>
										{/each}
									</select>
									{#if cohortsError}
										<p role="alert" class="mt-1.5 text-[11px] leading-5 text-danger">
											{cohortsError}
											<button
												type="button"
												onclick={() => void loadCohorts()}
												class="ml-1 rounded text-accent underline-offset-2 hover:underline focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
											>
												重新加载
											</button>
										</p>
									{:else if !cohortsLoading && cohorts.length === 0}
										<p class="mt-1.5 text-[11px] leading-5 text-muted">
											当前没有可选的行政班，请先在基础档案中创建。
										</p>
									{:else}
										<p class="mt-1.5 text-[11px] leading-5 text-muted">
											学生必须归属一个已存在的行政班。
										</p>
									{/if}
								</div>
							{/if}

							<button
								type="submit"
								disabled={creating}
								class="inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-70"
							>
								{#if creating}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在创建…
								{:else}
									新建人员
								{/if}
							</button>
						</form>
					</section>

					<section
						aria-labelledby="people-list-heading"
						class="flex min-w-0 flex-col overflow-hidden rounded-3xl border border-line bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6 xl:min-h-0"
					>
						<div class="flex shrink-0 flex-wrap items-center justify-between gap-3">
							<div>
								<h2 id="people-list-heading" class="text-lg font-semibold text-foreground">
									人员列表
								</h2>
								<p class="mt-1 text-xs text-muted">
									共 <span class="font-medium text-foreground">{total}</span> 人。
								</p>
							</div>
						</div>

						<form
							class="mt-5 grid shrink-0 gap-3 rounded-2xl border border-line/70 bg-midnight/30 p-3.5 sm:grid-cols-[minmax(160px,1fr)_150px_150px_auto]"
							role="search"
							onsubmit={handleSearch}
						>
							<div>
								<label for="people-query" class="mb-1 block text-[11px] font-medium text-muted">
									搜索账号或姓名
								</label>
								<input
									id="people-query"
									name="q"
									type="search"
									bind:value={query}
									placeholder="例如 T2026"
									class="h-10 w-full rounded-lg border border-line bg-midnight px-3 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none"
								/>
							</div>
							<div>
								<label for="people-kind" class="mb-1 block text-[11px] font-medium text-muted">
									人员类型筛选
								</label>
								<select
									id="people-kind"
									name="kind"
									bind:value={kindFilter}
									class="h-10 w-full rounded-lg border border-line bg-midnight px-2.5 text-sm text-foreground focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none"
								>
									<option value="">全部类型</option>
									{#each ROLE_FILTERS as role (role.value)}
										<option value={role.value}>{role.label}</option>
									{/each}
								</select>
							</div>
							<div>
								<label for="people-state" class="mb-1 block text-[11px] font-medium text-muted">
									状态筛选
								</label>
								<select
									id="people-state"
									name="state"
									bind:value={stateFilter}
									class="h-10 w-full rounded-lg border border-line bg-midnight px-2.5 text-sm text-foreground focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none"
								>
									<option value="">全部状态</option>
									{#each STATE_FILTERS as state (state.value)}
										<option value={state.value}>{state.label}</option>
									{/each}
								</select>
							</div>
							<div class="flex items-end gap-2">
								<button
									type="submit"
									class="inline-flex h-10 items-center justify-center rounded-lg bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
								>
									查询
								</button>
								<button
									type="button"
									onclick={clearFilters}
									class="inline-flex h-10 items-center justify-center rounded-lg border border-line px-3 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
								>
									清空
								</button>
							</div>
						</form>

						<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
						<div
							id="people-list-scroll"
							role="region"
							aria-label="人员列表滚动区"
							tabindex="0"
							class="mt-4 min-h-0 min-w-0 overflow-auto pr-1 focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none xl:flex-1 xl:overscroll-contain"
						>
							{#if listLoading}
								<p role="status" class="flex items-center gap-2 px-1 py-6 text-sm text-muted">
									<span
										class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在加载人员列表…
								</p>
							{:else if listError}
								<div class="rounded-2xl border border-danger/30 bg-danger/10 p-4">
									<p role="alert" class="text-sm leading-6 text-danger">{listError}</p>
									<button
										type="button"
										onclick={() => void loadPeople()}
										class="mt-3 inline-flex h-9 items-center justify-center rounded-lg border border-line px-3 text-xs font-medium text-foreground transition-colors hover:border-accent/40 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
									>
										重试
									</button>
								</div>
							{:else if people.length === 0}
								<div class="rounded-2xl border border-dashed border-line/80 px-5 py-10 text-center">
									<p class="text-sm text-muted">没有符合条件的人员。</p>
								</div>
							{:else}
								<table class="w-full min-w-[760px] border-collapse text-left text-sm">
									<caption class="sr-only">
										人员列表，包含资料编辑、审核、重置密码和停用操作
									</caption>
									<thead class="sticky top-0 z-10 bg-surface shadow-[0_1px_0_var(--color-line)]">
										<tr class="text-[11px] font-medium tracking-wide text-muted uppercase">
											<th scope="col" class="py-2 pr-4 font-medium">账号</th>
											<th scope="col" class="py-2 pr-4 font-medium">姓名</th>
											<th scope="col" class="py-2 pr-4 font-medium">类型</th>
											<th scope="col" class="py-2 pr-4 font-medium">行政班</th>
											<th scope="col" class="py-2 pr-4 font-medium">状态</th>
											<th scope="col" class="py-2 pr-4 font-medium">首次改密</th>
											<th scope="col" class="py-2 font-medium">操作</th>
										</tr>
									</thead>
									<tbody>
										{#each people as person (person.uid)}
											<tr class="border-t border-line/60 align-middle">
												<td class="py-3 pr-4 font-mono text-xs text-foreground">{person.uid}</td>
												<td class="py-3 pr-4 text-foreground">{person.full_name}</td>
												<td class="py-3 pr-4 text-muted">{ROLE_LABELS[person.kind]}</td>
												<td class="py-3 pr-4">
													{#if person.kind === 'STU' && person.cid}
														<span class="font-mono text-xs text-foreground">{person.cid}</span>
														{#if cohortName(person.cid)}
															<span class="block text-[11px] text-muted">
																{cohortName(person.cid)}
															</span>
														{/if}
													{:else}
														<span class="text-muted">—</span>
													{/if}
												</td>
												<td class="py-3 pr-4">
													<span
														class="inline-flex rounded-full border px-2.5 py-1 text-[11px] font-medium {stateBadgeClass(
															person.state
														)}"
													>
														{STATE_LABELS[person.state]}
													</span>
												</td>
												<td class="py-3 pr-4">
													{#if person.must_change_password}
														<span
															class="inline-flex rounded-full border border-accent/25 bg-accent/10 px-2 py-0.5 text-[10px] font-medium text-accent"
														>
															需改密
														</span>
													{:else}
														<span class="text-muted">—</span>
													{/if}
												</td>
												<td class="py-3">
													{#if person.kind === 'ADM'}
														<span class="text-xs text-muted">—</span>
													{:else if person.state === 'PENDING'}
														<div class="flex flex-wrap items-center gap-2">
															<button
																type="button"
																onclick={() => void runAction(person.uid, 'approve')}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-success/35 bg-success/10 px-2.5 text-xs font-medium text-success transition-colors hover:bg-success/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																通过
															</button>
															<button
																type="button"
																onclick={() => void runAction(person.uid, 'reject')}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-danger/35 bg-danger/10 px-2.5 text-xs font-medium text-danger transition-colors hover:bg-danger/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																驳回
															</button>
															<button
																type="button"
																onclick={() => void openEdit(person)}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																编辑资料
															</button>
														</div>
													{:else if person.state === 'ACTIVE'}
														<div class="flex flex-wrap items-center gap-2">
															<button
																type="button"
																onclick={() => void runAction(person.uid, 'reset')}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-2.5 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																重置密码
															</button>
															<button
																type="button"
																onclick={() => void runAction(person.uid, 'disable')}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-danger/40 hover:text-danger focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																停用
															</button>
															<button
																type="button"
																onclick={() => void openEdit(person)}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																编辑资料
															</button>
														</div>
													{:else}
														<div class="flex flex-wrap items-center gap-2">
															<button
																type="button"
																onclick={() => void runAction(person.uid, 'reset')}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-2.5 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																重置密码
															</button>
															<button
																type="button"
																onclick={() => void openEdit(person)}
																disabled={actionUid !== ''}
																class="inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
															>
																编辑资料
															</button>
														</div>
													{/if}
												</td>
											</tr>
										{/each}
									</tbody>
								</table>
							{/if}
						</div>
					</section>
				</div>
			</div>
		</div>

		{#if editingPerson}
			<dialog
				bind:this={editDialog}
				aria-labelledby="edit-person-heading"
				oncancel={handleEditCancel}
				onclose={handleEditClose}
				onclick={handleDialogClick}
				class="m-auto w-[min(92vw,34rem)] rounded-3xl border border-line bg-surface p-0 text-foreground shadow-[var(--shadow-panel)] backdrop:bg-midnight/75"
			>
				<form
					class="space-y-4 p-6"
					aria-label="编辑人员资料"
					novalidate
					onsubmit={handleEditSubmit}
				>
					<div class="flex items-start justify-between gap-3">
						<div>
							<h2 id="edit-person-heading" class="text-lg font-semibold text-foreground">
								编辑人员资料
							</h2>
							<p class="mt-1 text-xs leading-5 text-muted">
								账号 <span class="font-mono text-foreground">{editingPerson.uid}</span> ·
								{ROLE_LABELS[editingPerson.kind]}；账号与人员类型不可修改。
							</p>
						</div>
						<button
							type="button"
							aria-label="关闭"
							onclick={() => editDialog?.close()}
							disabled={editSaving}
							class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-lg border border-line text-base leading-none text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
						>
							×
						</button>
					</div>

					{#if editError}
						<p
							role="alert"
							class="rounded-xl border border-danger/30 bg-danger/10 px-3.5 py-2.5 text-sm leading-6 text-danger"
						>
							{editError}
						</p>
					{/if}

					<div>
						<label for="edit-name" class="mb-1.5 block text-xs font-medium text-muted">
							姓名
						</label>
						<input
							id="edit-name"
							name="full_name"
							type="text"
							bind:this={editNameInput}
							bind:value={editName}
							disabled={editSaving}
							autocomplete="off"
							placeholder="请输入姓名"
							class="h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
						/>
						<p class="mt-1.5 text-[11px] leading-5 text-muted">1–40 个字符。</p>
					</div>

					{#if editingPerson.kind === 'STU'}
						<div>
							<label for="edit-cid" class="mb-1.5 block text-xs font-medium text-muted">
								行政班
							</label>
							<select
								id="edit-cid"
								name="cid"
								bind:value={editCid}
								disabled={editSaving || cohortsLoading || Boolean(cohortsError)}
								class="h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
							>
								<option value="">请选择行政班</option>
								{#each cohorts as cohort (cohort.cid)}
									<option value={cohort.cid}>{cohort.cid} · {cohort.cname}</option>
								{/each}
							</select>
							{#if cohortsError}
								<p role="alert" class="mt-1.5 text-[11px] leading-5 text-danger">
									{cohortsError}
									<button
										type="button"
										onclick={() => void loadCohorts()}
										class="ml-1 rounded text-accent underline-offset-2 hover:underline focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
									>
										重新加载
									</button>
								</p>
							{:else}
								<p class="mt-1.5 text-[11px] leading-5 text-muted">
									调整后该学生归属新的行政班，已有选课和成绩不受影响。
								</p>
							{/if}
						</div>
					{/if}

					<div class="flex flex-wrap items-center justify-end gap-2 pt-1">
						<button
							type="button"
							onclick={() => editDialog?.close()}
							disabled={editSaving}
							class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
						>
							取消
						</button>
						<button
							type="submit"
							disabled={editSaving}
							class="inline-flex h-10 items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-70"
						>
							{#if editSaving}
								<span
									class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
									aria-hidden="true"
								></span>
								正在保存…
							{:else}
								保存修改
							{/if}
						</button>
					</div>
				</form>
			</dialog>
		{/if}
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
