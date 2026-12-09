import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/custom-fields',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::index
* @see app/Http/Controllers/FieldDefinitionController.php:21
* @route '/custom-fields'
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
* @see \App\Http\Controllers\FieldDefinitionController::store
* @see app/Http/Controllers/FieldDefinitionController.php:29
* @route '/custom-fields'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/custom-fields',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\FieldDefinitionController::store
* @see app/Http/Controllers/FieldDefinitionController.php:29
* @route '/custom-fields'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\FieldDefinitionController::store
* @see app/Http/Controllers/FieldDefinitionController.php:29
* @route '/custom-fields'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::store
* @see app/Http/Controllers/FieldDefinitionController.php:29
* @route '/custom-fields'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::store
* @see app/Http/Controllers/FieldDefinitionController.php:29
* @route '/custom-fields'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
export const update = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put","patch"],
    url: '/custom-fields/{field}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
update.url = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { field: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { field: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            field: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        field: typeof args.field === 'object'
        ? args.field.id
        : args.field,
    }

    return update.definition.url
            .replace('{field}', parsedArgs.field.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
update.put = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
update.patch = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
const updateForm = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
updateForm.put = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::update
* @see app/Http/Controllers/FieldDefinitionController.php:50
* @route '/custom-fields/{field}'
*/
updateForm.patch = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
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
* @see \App\Http\Controllers\FieldDefinitionController::destroy
* @see app/Http/Controllers/FieldDefinitionController.php:63
* @route '/custom-fields/{field}'
*/
export const destroy = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/custom-fields/{field}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\FieldDefinitionController::destroy
* @see app/Http/Controllers/FieldDefinitionController.php:63
* @route '/custom-fields/{field}'
*/
destroy.url = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { field: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { field: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            field: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        field: typeof args.field === 'object'
        ? args.field.id
        : args.field,
    }

    return destroy.definition.url
            .replace('{field}', parsedArgs.field.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\FieldDefinitionController::destroy
* @see app/Http/Controllers/FieldDefinitionController.php:63
* @route '/custom-fields/{field}'
*/
destroy.delete = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::destroy
* @see app/Http/Controllers/FieldDefinitionController.php:63
* @route '/custom-fields/{field}'
*/
const destroyForm = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\FieldDefinitionController::destroy
* @see app/Http/Controllers/FieldDefinitionController.php:63
* @route '/custom-fields/{field}'
*/
destroyForm.delete = (args: { field: number | { id: number } } | [field: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy.form = destroyForm

const fields = {
    index: Object.assign(index, index),
    store: Object.assign(store, store),
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
}

export default fields