import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/webhooks',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\WebhookController::index
* @see app/Http/Controllers/WebhookController.php:15
* @route '/webhooks'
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
* @see \App\Http\Controllers\WebhookController::store
* @see app/Http/Controllers/WebhookController.php:24
* @route '/webhooks'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/webhooks',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\WebhookController::store
* @see app/Http/Controllers/WebhookController.php:24
* @route '/webhooks'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebhookController::store
* @see app/Http/Controllers/WebhookController.php:24
* @route '/webhooks'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::store
* @see app/Http/Controllers/WebhookController.php:24
* @route '/webhooks'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::store
* @see app/Http/Controllers/WebhookController.php:24
* @route '/webhooks'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
export const update = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put","patch"],
    url: '/webhooks/{webhook}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
update.url = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { webhook: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { webhook: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            webhook: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        webhook: typeof args.webhook === 'object'
        ? args.webhook.id
        : args.webhook,
    }

    return update.definition.url
            .replace('{webhook}', parsedArgs.webhook.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
update.put = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
update.patch = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
const updateForm = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
updateForm.put = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::update
* @see app/Http/Controllers/WebhookController.php:33
* @route '/webhooks/{webhook}'
*/
updateForm.patch = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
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
* @see \App\Http\Controllers\WebhookController::destroy
* @see app/Http/Controllers/WebhookController.php:42
* @route '/webhooks/{webhook}'
*/
export const destroy = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/webhooks/{webhook}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\WebhookController::destroy
* @see app/Http/Controllers/WebhookController.php:42
* @route '/webhooks/{webhook}'
*/
destroy.url = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { webhook: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { webhook: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            webhook: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        webhook: typeof args.webhook === 'object'
        ? args.webhook.id
        : args.webhook,
    }

    return destroy.definition.url
            .replace('{webhook}', parsedArgs.webhook.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebhookController::destroy
* @see app/Http/Controllers/WebhookController.php:42
* @route '/webhooks/{webhook}'
*/
destroy.delete = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\WebhookController::destroy
* @see app/Http/Controllers/WebhookController.php:42
* @route '/webhooks/{webhook}'
*/
const destroyForm = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::destroy
* @see app/Http/Controllers/WebhookController.php:42
* @route '/webhooks/{webhook}'
*/
destroyForm.delete = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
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
* @see \App\Http\Controllers\WebhookController::test
* @see app/Http/Controllers/WebhookController.php:54
* @route '/webhooks/{webhook}/test'
*/
export const test = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: test.url(args, options),
    method: 'post',
})

test.definition = {
    methods: ["post"],
    url: '/webhooks/{webhook}/test',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\WebhookController::test
* @see app/Http/Controllers/WebhookController.php:54
* @route '/webhooks/{webhook}/test'
*/
test.url = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { webhook: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { webhook: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            webhook: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        webhook: typeof args.webhook === 'object'
        ? args.webhook.id
        : args.webhook,
    }

    return test.definition.url
            .replace('{webhook}', parsedArgs.webhook.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebhookController::test
* @see app/Http/Controllers/WebhookController.php:54
* @route '/webhooks/{webhook}/test'
*/
test.post = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: test.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::test
* @see app/Http/Controllers/WebhookController.php:54
* @route '/webhooks/{webhook}/test'
*/
const testForm = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: test.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebhookController::test
* @see app/Http/Controllers/WebhookController.php:54
* @route '/webhooks/{webhook}/test'
*/
testForm.post = (args: { webhook: number | { id: number } } | [webhook: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: test.url(args, options),
    method: 'post',
})

test.form = testForm

const webhooks = {
    index: Object.assign(index, index),
    store: Object.assign(store, store),
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
    test: Object.assign(test, test),
}

export default webhooks