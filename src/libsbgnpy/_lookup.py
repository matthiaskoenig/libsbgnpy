"""ID lookup shared by the dictionary and dataclass representations."""

from typing import TYPE_CHECKING, Any, SupportsIndex, overload

_CHILDREN = {
    "maps": "map",
    "glyphs": "glyph",
    "arcs": "arc",
    "ports": "port",
    "arc_groups": "arcgroup",
}


def _id(item: Any) -> str | None:
    return item.get("id") if isinstance(item, dict) else getattr(item, "id", None)


class IdList[T](list[T]):
    """Ordered children with live lookup by ID, index or slice."""

    @overload
    def __getitem__(self, key: SupportsIndex | str, /) -> T: ...

    @overload
    def __getitem__(self, key: slice, /) -> list[T]: ...

    def __getitem__(self, key: SupportsIndex | str | slice, /) -> T | list[T]:
        """Return the matching child or raise KeyError for an unknown ID."""
        if isinstance(key, str):
            for item in self:
                if _id(item) == key:
                    return item
            raise KeyError(key)
        return super().__getitem__(key)


def find_by_id(root: Any, identifier: str) -> Any:
    """Search the current tree, including nested glyphs, arc groups and ports."""
    if _id(root) == identifier:
        return root
    for plural, singular in _CHILDREN.items():
        children = (
            root.get(plural, ())
            if isinstance(root, dict)
            else getattr(root, singular, ())
        )
        for child in children:
            match = find_by_id(child, identifier)
            if match is not None:
                return match
    return None


# Dataclass constructors accept ordinary lists, but reads also support IDs.
# Keep the schema's list annotations at runtime for xsdata and get_type_hints.
if TYPE_CHECKING:

    class Children[T]:
        """Describe the different input and output types of a child collection."""

        def __get__(self, instance: object, owner: type) -> IdList[T]:
            """Return the ordered children."""
            ...

        def __set__(self, instance: object, value: list[T]) -> None:
            """Accept a list when creating or editing an object."""
            ...
else:
    Children = list


class IdLookup:
    """Add ID lookup to schema objects without changing their XML fields."""

    def __setattr__(self, name: str, value: Any) -> None:
        """Enable ID indexing on construction and after replacing a collection."""
        if name in ("map", "glyph", "arc", "port") and type(value) is list:
            value = IdList(value)
        super().__setattr__(name, value)

    def get_by_id(self, identifier: str) -> Any:
        """Return the matching object in this subtree, or None."""
        return find_by_id(self, identifier)
