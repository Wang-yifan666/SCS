<script lang="ts">
	import { onMount } from 'svelte';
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
		type Cohort,
		type Person,
		type PersonKind
	} from '../../../lib/api/admin';
	import {
		errorMessage as describeError,
		isAuthExpired,
		isPasswordChangeRequired
	} from '../../../lib/api/client';
	import {
		homePathFor,
		initialPasswordFor,
		ROLE_FILTERS,
		ROLE_LABELS,
		STATE_FILTERS,
		STATE_LABELS
	} from '../../../lib/auth/roles';
	import { clearSession, requireSession } from '../../../lib/auth/session';
	import AppHeader from '../../../lib/components/AppHeader.svelte';

	type FilterState = '' | AccountState;
	type FilterKind = '' | Role;
	type PersonAction = 'approve' | 'reject' | 'reset' | 'disable';

	let user = $state<Profile | null>(null);
	let token = '';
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

	onMount(() => {
		void boot();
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

	async function redirectOnAuthFailure(cause: unknown): Promise<boolean> {
		if (isPasswordChangeRequired(cause)) {
			await goto(resolve('/change-password'), { replaceState: true });
			return true;
		}
		if (isAuthExpired(cause)) {
			clearSession();
			await goto(resolve('/'), { replaceState: true });
			return true;
		}
		return false;
	}

	async function boot() {
		bootError = '';
		listError = '';

		try {
			const session = await requireSession();
			if (!session) {
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			if (session.user.must_change_password) {
				await goto(resolve('/change-password'), { replaceState: true });
				return;
			}
			if (session.user.kind !== 'ADM') {
				await goto(resolve(homePathFor(session.user.kind)), { replaceState: true });
				return;
			}

			token = session.token;
			user = session.user;
			await Promise.all([loadPeople(), loadCohorts()]);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载人员管理，请稍后重试。');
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
		if (actionUid || creating) return;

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

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

<svelte:head>
	<title>人员管理 · SCS Student Course System</title>
	<meta name="description" content="管理员新建人员、审核申请、重置初始密码和停用账号。" />
</svelte:head>

{#if user}
	<div class="min-h-screen bg-midnight text-foreground xl:h-screen xl:overflow-hidden">
		<div class="page-aura pointer-events-none fixed inset-0" aria-hidden="true"></div>
		<div class="page-grid pointer-events-none fixed inset-0" aria-hidden="true"></div>

		<div class="relative z-10 flex min-h-screen flex-col xl:h-full xl:min-h-0">
			<AppHeader {user} homeHref="/admin/people" />

			<main
				class="mx-auto flex w-full max-w-[1320px] flex-1 flex-col px-5 py-6 sm:px-8 lg:px-10 xl:min-h-0 xl:py-5"
			>
				<div class="shrink-0">
					<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
						Admin workspace
					</p>
					<h1 class="mt-3 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
						人员管理
					</h1>
					<p class="mt-3 max-w-2xl text-sm leading-6 text-muted">
						新建人员会自动写入默认初始密码。
					</p>
				</div>

				{#if notice || error}
					<div
						class="pointer-events-none fixed bottom-4 left-1/2 z-50 w-full max-w-xl -translate-x-1/2 px-4 sm:bottom-6 xl:top-20 xl:right-8 xl:bottom-auto xl:left-auto xl:translate-x-0 xl:px-0"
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
					class="mt-5 grid items-start gap-6 xl:min-h-0 xl:flex-1 xl:grid-cols-[minmax(300px,360px)_minmax(0,1fr)] xl:items-stretch"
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
								<table class="w-full min-w-[680px] border-collapse text-left text-sm">
									<caption class="sr-only">人员列表，包含审核、重置密码和停用操作</caption>
									<thead class="sticky top-0 z-10 bg-surface shadow-[0_1px_0_var(--color-line)]">
										<tr class="text-[11px] font-medium tracking-wide text-muted uppercase">
											<th scope="col" class="py-2 pr-4 font-medium">账号</th>
											<th scope="col" class="py-2 pr-4 font-medium">姓名</th>
											<th scope="col" class="py-2 pr-4 font-medium">类型</th>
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
														</div>
													{:else}
														<button
															type="button"
															onclick={() => void runAction(person.uid, 'reset')}
															disabled={actionUid !== ''}
															class="inline-flex h-8 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-2.5 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60"
														>
															重置密码
														</button>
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
			</main>
		</div>
	</div>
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
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载人员管理…
		</p>
	</main>
{/if}

<style>
	/* 人员列表内部滚动条：细窄、半透明，悬停时略明显，避免遮挡列表内容。 */
	#people-list-scroll::-webkit-scrollbar {
		width: 10px;
		height: 10px;
	}

	#people-list-scroll::-webkit-scrollbar-track {
		background: transparent;
	}

	#people-list-scroll::-webkit-scrollbar-button {
		display: none;
		width: 0;
		height: 0;
	}

	#people-list-scroll::-webkit-scrollbar-thumb {
		border: 3px solid transparent;
		border-radius: 999px;
		background-color: rgba(216, 166, 232, 0.28);
		background-clip: content-box;
	}

	#people-list-scroll:hover::-webkit-scrollbar-thumb {
		background-color: rgba(216, 166, 232, 0.55);
		background-clip: content-box;
	}

	#people-list-scroll::-webkit-scrollbar-corner {
		background: transparent;
	}

	/* Firefox 不支持 ::-webkit-scrollbar，使用标准滚动条属性。 */
	@supports not selector(::-webkit-scrollbar) {
		#people-list-scroll {
			scrollbar-width: thin;
			scrollbar-color: rgba(216, 166, 232, 0.32) transparent;
		}
	}
</style>
