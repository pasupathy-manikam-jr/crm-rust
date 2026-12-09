import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/mailboxes',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\MailboxController::index
* @see app/Http/Controllers/MailboxController.php:17
* @route '/mailboxes'
*/
indexForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

index.form = indexForm

/**
* @see \App\Http\Controllers\MailboxController::store
* @see app/Http/Controllers/MailboxController.php:26
* @route '/mailboxes'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/mailboxes',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\MailboxController::store
* @see app/Http/Controllers/MailboxController.php:26
* @route '/mailboxes'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\MailboxController::store
* @see app/Http/Controllers/MailboxController.php:26
* @route '/mailboxes'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::store
* @see app/Http/Controllers/MailboxController.php:26
* @route '/mailboxes'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::store
* @see app/Http/Controllers/MailboxController.php:26
* @route '/mailboxes'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
export const update = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put","patch"],
    url: '/mailboxes/{mailbox}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
update.url = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { mailbox: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { mailbox: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            mailbox: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        mailbox: typeof args.mailbox === 'object'
        ? args.mailbox.id
        : args.mailbox,
    }

    return update.definition.url
            .replace('{mailbox}', parsedArgs.mailbox.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
update.put = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
update.patch = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
const updateForm = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
updateForm.put = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::update
* @see app/Http/Controllers/MailboxController.php:35
* @route '/mailboxes/{mailbox}'
*/
updateForm.patch = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update.form = updateForm

/**
* @see \App\Http\Controllers\MailboxController::destroy
* @see app/Http/Controllers/MailboxController.php:44
* @route '/mailboxes/{mailbox}'
*/
export const destroy = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/mailboxes/{mailbox}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\MailboxController::destroy
* @see app/Http/Controllers/MailboxController.php:44
* @route '/mailboxes/{mailbox}'
*/
destroy.url = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { mailbox: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { mailbox: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            mailbox: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        mailbox: typeof args.mailbox === 'object'
        ? args.mailbox.id
        : args.mailbox,
    }

    return destroy.definition.url
            .replace('{mailbox}', parsedArgs.mailbox.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\MailboxController::destroy
* @see app/Http/Controllers/MailboxController.php:44
* @route '/mailboxes/{mailbox}'
*/
destroy.delete = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\MailboxController::destroy
* @see app/Http/Controllers/MailboxController.php:44
* @route '/mailboxes/{mailbox}'
*/
const destroyForm = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::destroy
* @see app/Http/Controllers/MailboxController.php:44
* @route '/mailboxes/{mailbox}'
*/
destroyForm.delete = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy.form = destroyForm

/**
* @see \App\Http\Controllers\MailboxController::test
* @see app/Http/Controllers/MailboxController.php:53
* @route '/mailboxes/{mailbox}/test'
*/
export const test = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: test.url(args, options),
    method: 'post',
})

test.definition = {
    methods: ["post"],
    url: '/mailboxes/{mailbox}/test',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\MailboxController::test
* @see app/Http/Controllers/MailboxController.php:53
* @route '/mailboxes/{mailbox}/test'
*/
test.url = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { mailbox: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { mailbox: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            mailbox: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        mailbox: typeof args.mailbox === 'object'
        ? args.mailbox.id
        : args.mailbox,
    }

    return test.definition.url
            .replace('{mailbox}', parsedArgs.mailbox.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\MailboxController::test
* @see app/Http/Controllers/MailboxController.php:53
* @route '/mailboxes/{mailbox}/test'
*/
test.post = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: test.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::test
* @see app/Http/Controllers/MailboxController.php:53
* @route '/mailboxes/{mailbox}/test'
*/
const testForm = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: test.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::test
* @see app/Http/Controllers/MailboxController.php:53
* @route '/mailboxes/{mailbox}/test'
*/
testForm.post = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: test.url(args, options),
    method: 'post',
})

test.form = testForm

/**
* @see \App\Http\Controllers\MailboxController::sync
* @see app/Http/Controllers/MailboxController.php:65
* @route '/mailboxes/{mailbox}/sync'
*/
export const sync = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: sync.url(args, options),
    method: 'post',
})

sync.definition = {
    methods: ["post"],
    url: '/mailboxes/{mailbox}/sync',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\MailboxController::sync
* @see app/Http/Controllers/MailboxController.php:65
* @route '/mailboxes/{mailbox}/sync'
*/
sync.url = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { mailbox: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { mailbox: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            mailbox: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        mailbox: typeof args.mailbox === 'object'
        ? args.mailbox.id
        : args.mailbox,
    }

    return sync.definition.url
            .replace('{mailbox}', parsedArgs.mailbox.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\MailboxController::sync
* @see app/Http/Controllers/MailboxController.php:65
* @route '/mailboxes/{mailbox}/sync'
*/
sync.post = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: sync.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::sync
* @see app/Http/Controllers/MailboxController.php:65
* @route '/mailboxes/{mailbox}/sync'
*/
const syncForm = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: sync.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\MailboxController::sync
* @see app/Http/Controllers/MailboxController.php:65
* @route '/mailboxes/{mailbox}/sync'
*/
syncForm.post = (args: { mailbox: number | { id: number } } | [mailbox: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: sync.url(args, options),
    method: 'post',
})

sync.form = syncForm

const mailboxes = {
    index: Object.assign(index, index),
    store: Object.assign(store, store),
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
    test: Object.assign(test, test),
    sync: Object.assign(sync, sync),
}

export default mailboxes