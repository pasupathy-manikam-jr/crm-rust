import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/api/v1/contracts',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::index
* @see app/Http/Controllers/Api/V1/RecordController.php:48
* @route '/api/v1/contracts'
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
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
export const show = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/api/v1/contracts/{contract}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show.url = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contract: args }
    }

    if (Array.isArray(args)) {
        args = {
            contract: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contract: args.contract,
    }

    return show.definition.url
            .replace('{contract}', parsedArgs.contract.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show.get = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
show.head = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
const showForm = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
showForm.get = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::show
* @see app/Http/Controllers/Api/V1/RecordController.php:78
* @route '/api/v1/contracts/{contract}'
*/
showForm.head = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show.form = showForm

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/api/v1/contracts',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::store
* @see app/Http/Controllers/Api/V1/RecordController.php:86
* @route '/api/v1/contracts'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
export const update = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put","patch"],
    url: '/api/v1/contracts/{contract}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update.url = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contract: args }
    }

    if (Array.isArray(args)) {
        args = {
            contract: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contract: args.contract,
    }

    return update.definition.url
            .replace('{contract}', parsedArgs.contract.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update.put = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
update.patch = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
const updateForm = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
updateForm.put = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::update
* @see app/Http/Controllers/Api/V1/RecordController.php:99
* @route '/api/v1/contracts/{contract}'
*/
updateForm.patch = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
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
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
export const destroy = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/api/v1/contracts/{contract}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
destroy.url = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { contract: args }
    }

    if (Array.isArray(args)) {
        args = {
            contract: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        contract: args.contract,
    }

    return destroy.definition.url
            .replace('{contract}', parsedArgs.contract.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
destroy.delete = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
const destroyForm = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\Api\V1\RecordController::destroy
* @see app/Http/Controllers/Api/V1/RecordController.php:113
* @route '/api/v1/contracts/{contract}'
*/
destroyForm.delete = (args: { contract: string | number } | [contract: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy.form = destroyForm

const contracts = {
    index: Object.assign(index, index),
    show: Object.assign(show, show),
    store: Object.assign(store, store),
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
}

export default contracts