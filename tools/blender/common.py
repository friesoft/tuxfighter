"""Shared Blender 4.0 helpers for sculpting, PBR materials, rigging, animation & glTF export."""

import math
import os
import bpy
import bmesh
from mathutils import Vector, Euler, Matrix


def reset_scene():
    """Clear all objects, meshes, materials, armatures, and actions for a clean export."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    # Ensure a default collection exists
    if not bpy.context.scene.collection:
        col = bpy.data.collections.new("Collection")
        bpy.context.scene.collection.children.link(col)


def make_pbr_mat(
    name,
    base_rgba,
    metallic=0.0,
    roughness=0.45,
    emission_rgba=None,
    emission_strength=0.0,
    coat=0.0,
    alpha=1.0,
):
    """Create a crisp Blender 4.0 Principled BSDF material (glTF-friendly)."""
    mat = bpy.data.materials.get(name)
    if mat is not None:
        return mat
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf is not None:
        bsdf.inputs["Base Color"].default_value = base_rgba
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
        if "Coat Weight" in bsdf.inputs:
            bsdf.inputs["Coat Weight"].default_value = coat
        if "Alpha" in bsdf.inputs:
            bsdf.inputs["Alpha"].default_value = alpha
        if emission_rgba is not None and emission_strength > 0.0:
            if "Emission Color" in bsdf.inputs:
                bsdf.inputs["Emission Color"].default_value = emission_rgba
            if "Emission Strength" in bsdf.inputs:
                bsdf.inputs["Emission Strength"].default_value = emission_strength
    if alpha < 0.99:
        mat.blend_method = "BLEND" if hasattr(mat, "blend_method") else "OPAQUE"
    return mat


def _finish_obj(obj, mat, smooth=True, bevel_width=0.0, bevel_segs=2, subsurf=0):
    if mat is not None:
        if obj.data.materials:
            obj.data.materials[0] = mat
        else:
            obj.data.materials.append(mat)

    if bevel_width > 0.0:
        bev = obj.modifiers.new(name="Bevel", type="BEVEL")
        bev.width = bevel_width
        bev.segments = bevel_segs
        bev.limit_method = "ANGLE"
        bev.angle_limit = math.radians(32.0)

    if subsurf > 0:
        sub = obj.modifiers.new(name="Subsurf", type="SUBSURF")
        sub.levels = subsurf
        sub.render_levels = subsurf

    # Apply modifiers cleanly so geometry is baked and compact
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)
    for mod in list(obj.modifiers):
        try:
            bpy.ops.object.modifier_apply(modifier=mod.name)
        except RuntimeError:
            pass
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    if smooth:
        bpy.ops.object.shade_smooth()
    obj.select_set(False)
    return obj


def add_sphere(name, loc, scale, mat, segments=20, rings=14, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=segments, ring_count=rings, radius=1.0, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish_obj(obj, mat, smooth=True)


def add_beveled_box(
    name, loc, size, mat, rot=(0, 0, 0), bevel_width=0.04, bevel_segs=2, subsurf=0
):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = size
    return _finish_obj(
        obj, mat, smooth=True, bevel_width=bevel_width, bevel_segs=bevel_segs, subsurf=subsurf
    )


def add_cylinder(name, loc, radius, depth, mat, verts=16, rot=(0, 0, 0), bevel_width=0.0):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=verts, radius=radius, depth=depth, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    return _finish_obj(obj, mat, smooth=True, bevel_width=bevel_width, bevel_segs=2)


def add_cone(name, loc, r1, r2, depth, mat, verts=14, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cone_add(
        vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot
    )
    obj = bpy.context.active_object
    obj.name = name
    return _finish_obj(obj, mat, smooth=True)


def add_torus(name, loc, major_r, minor_r, mat, major_seg=22, minor_seg=10, rot=(0, 0, 0), scale=(1, 1, 1)):
    bpy.ops.mesh.primitive_torus_add(
        major_segments=major_seg,
        minor_segments=minor_seg,
        major_radius=major_r,
        minor_radius=minor_r,
        location=loc,
        rotation=rot,
    )
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return _finish_obj(obj, mat, smooth=True)


def add_capsule(name, loc, radius, length, mat, rot=(0, 0, 0), verts=14):
    """Create a smooth rounded capsule along local Z."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=verts, v_segments=10, radius=radius)
    half = length * 0.5
    for v in bm.verts:
        if v.co.z > 0.0:
            v.co.z += half
        elif v.co.z < 0.0:
            v.co.z -= half
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    obj.location = loc
    obj.rotation_euler = rot
    return _finish_obj(obj, mat, smooth=True)


def create_armature(name, bone_specs):
    """Create a clean armature from list of (bone_name, head, tail, parent_name_or_None)."""
    arm_data = bpy.data.armatures.new(name)
    arm_obj = bpy.data.objects.new(name, arm_data)
    bpy.context.scene.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    created = {}
    for bname, head, tail, parent in bone_specs:
        b = arm_data.edit_bones.new(bname)
        b.head = Vector(head)
        b.tail = Vector(tail)
        if parent is not None:
            b.parent = created[parent]
        created[bname] = b
    bpy.ops.object.mode_set(mode="OBJECT")
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
    return arm_obj


def bind_parts_to_bones(armature, part_bone_pairs):
    """Join parts into one crisp skinned mesh with deterministic 100% rigid bone weights."""
    # Assign each part its bone's vertex group before joining
    for obj, bname in part_bone_pairs:
        vg = obj.vertex_groups.get(bname) or obj.vertex_groups.new(name=bname)
        all_idx = [v.index for v in obj.data.vertices]
        vg.add(all_idx, 1.0, "REPLACE")

    bpy.ops.object.select_all(action="DESELECT")
    objs = [p[0] for p in part_bone_pairs]
    for obj in objs:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = f"{armature.name}_Mesh"

    # Parent to armature with Armature modifier
    joined.parent = armature
    mod = joined.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = armature
    mod.use_vertex_groups = True
    bpy.ops.object.select_all(action="DESELECT")
    return joined


def add_pose_action(armature, action_name, fps, frame_count, pose_fn):
    """Create a looping keyframed Action and push it to its own NLA track for glTF export.

    `pose_fn(pb_dict, t)` receives pose bones and normalized cycle time `t` in `[0.0, 1.0]`.
    It returns a dict `{bone_name: (loc_offset, rot_euler_xyz, scale_opt)}`.
    """
    scene = bpy.context.scene
    scene.render.fps = fps
    scene.frame_start = 1
    scene.frame_end = frame_count

    armature.animation_data_create()
    action = bpy.data.actions.new(name=action_name)
    action.use_fake_user = True
    armature.animation_data.action = action

    pb_map = {pb.name: pb for pb in armature.pose.bones}
    steps = max(frame_count, 2)
    sample_frames = sorted(set([1] + list(range(1, steps + 1, max(1, steps // 8))) + [steps]))

    for frame in sample_frames:
        t = (frame - 1) / float(steps - 1) if steps > 1 else 0.0
        # Reset pose
        for pb in pb_map.values():
            pb.location = (0.0, 0.0, 0.0)
            pb.rotation_euler = (0.0, 0.0, 0.0)
            pb.scale = (1.0, 1.0, 1.0)
        updates = pose_fn(pb_map, t) or {}
        for bname, vals in updates.items():
            pb = pb_map.get(bname)
            if pb is None:
                continue
            loc = vals[0] if len(vals) > 0 and vals[0] is not None else (0.0, 0.0, 0.0)
            rot = vals[1] if len(vals) > 1 and vals[1] is not None else (0.0, 0.0, 0.0)
            scl = vals[2] if len(vals) > 2 and vals[2] is not None else (1.0, 1.0, 1.0)
            pb.location = loc
            pb.rotation_euler = rot
            pb.scale = scl
            pb.keyframe_insert(data_path="location", frame=frame)
            pb.keyframe_insert(data_path="rotation_euler", frame=frame)
            pb.keyframe_insert(data_path="scale", frame=frame)

    # Smooth linear/bezier interpolation for seamless loops
    for fcurve in action.fcurves:
        for kp in fcurve.keyframe_points:
            kp.interpolation = "LINEAR" if action_name in ("Move",) and "rot" in fcurve.data_path else "BEZIER"

    track = armature.animation_data.nla_tracks.new()
    track.name = action_name
    strip = track.strips.new(action_name, 1, action)
    strip.name = action_name
    armature.animation_data.action = None

    # Leave rest pose clean
    for pb in pb_map.values():
        pb.location = (0.0, 0.0, 0.0)
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.scale = (1.0, 1.0, 1.0)


def join_static_parts(name, objs):
    """Join static prop/world meshes into a single draw-call-friendly object."""
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objs:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    joined = bpy.context.active_object
    joined.name = name
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    bpy.ops.object.select_all(action="DESELECT")
    return joined


def export_glb(filepath, objects, has_animations=True):
    """Export selected objects to an optimized glTF binary (.glb) compatible with Bevy 0.20 & WebGL2."""
    os.makedirs(os.path.dirname(filepath), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objects:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]

    bpy.ops.export_scene.gltf(
        filepath=filepath,
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_animations=has_animations,
        export_animation_mode="NLA_TRACKS" if has_animations else "ACTIONS",
        export_nla_strips=has_animations,
        export_optimize_animation_size=True,
        export_skins=has_animations,
        export_all_influences=False,
    )
    size_kb = os.path.getsize(filepath) / 1024.0
    print(f"  [glTF] Exported {os.path.basename(filepath):32s} ({size_kb:6.1f} KB)")
